use anyhow::{Context, Result};
use tree_sitter::{Node, Parser};

use crate::model::{PhpClassInfo, RouteEntry};

fn node_text<'a>(node: Node<'a>, src: &'a str) -> &'a str {
    node.utf8_text(src.as_bytes()).unwrap_or("")
}

fn new_php_parser() -> Result<Parser> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_php::LANGUAGE_PHP.into())
        .context("Failed to load tree-sitter PHP grammar")?;
    Ok(parser)
}

/// Extracts class metadata (namespace, imports, base class, traits, methods) from a PHP file.
pub fn parse_php_class(rel_path: &str, src: &str) -> Result<Option<PhpClassInfo>> {
    let mut parser = new_php_parser()?;
    let tree = parser
        .parse(src, None)
        .context("Tree-sitter failed to parse PHP source")?;

    let root = tree.root_node();
    let mut namespace: Option<String> = None;
    let mut imports = Vec::new();
    let mut class_info: Option<PhpClassInfo> = None;

    let mut cursor = root.walk();
    for child in root.children(&mut cursor) {
        match child.kind() {
            "namespace_definition" => {
                if let Some(name_node) = child.child_by_field_name("name") {
                    namespace = Some(node_text(name_node, src).to_string());
                }
            }
            "namespace_use_declaration" => {
                collect_imports(child, src, &mut imports);
            }
            "class_declaration" if class_info.is_none() => {
                class_info = Some(extract_class(child, rel_path, src));
            }
            _ => {}
        }
    }

    if let Some(mut info) = class_info {
        info.namespace = namespace;
        info.imports = imports;
        return Ok(Some(info));
    }

    Ok(None)
}

fn collect_imports(node: Node<'_>, src: &str, out: &mut Vec<String>) {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "namespace_use_clause" {
            let text = node_text(child, src).trim().to_string();
            if !text.is_empty() {
                out.push(text);
            }
        }
    }
}

fn extract_class(node: Node<'_>, rel_path: &str, src: &str) -> PhpClassInfo {
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(n, src).to_string())
        .unwrap_or_else(|| "Anonymous".to_string());

    let mut extends = None;
    let mut traits = Vec::new();
    let mut methods = Vec::new();

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        match child.kind() {
            "base_clause" => {
                let raw = node_text(child, src)
                    .trim_start_matches("extends")
                    .trim()
                    .to_string();
                if !raw.is_empty() {
                    extends = Some(raw);
                }
            }
            "declaration_list" => {
                let mut body_cursor = child.walk();
                for member in child.children(&mut body_cursor) {
                    match member.kind() {
                        "use_declaration" => {
                            let raw = node_text(member, src)
                                .trim_start_matches("use")
                                .trim_end_matches(';')
                                .trim()
                                .to_string();
                            if !raw.is_empty() {
                                traits.push(raw);
                            }
                        }
                        "method_declaration" => {
                            if let Some(m_name) = member.child_by_field_name("name") {
                                methods.push(node_text(m_name, src).to_string());
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    PhpClassInfo {
        name,
        path: rel_path.to_string(),
        namespace: None,
        extends,
        traits,
        imports: Vec::new(),
        methods,
    }
}

/// Extracts `Route::<method>(...)` registrations from a Laravel route file.
pub fn parse_php_routes(rel_path: &str, src: &str) -> Result<Vec<RouteEntry>> {
    let mut parser = new_php_parser()?;
    let tree = parser
        .parse(src, None)
        .context("Tree-sitter failed to parse PHP routes")?;

    let mut routes = Vec::new();
    collect_route_calls(tree.root_node(), rel_path, src, &mut routes);
    Ok(routes)
}

fn collect_route_calls(node: Node<'_>, rel_path: &str, src: &str, out: &mut Vec<RouteEntry>) {
    if node.kind() == "scoped_call_expression" {
        let scope = node
            .child_by_field_name("scope")
            .map(|n| node_text(n, src))
            .unwrap_or("");
        let name = node
            .child_by_field_name("name")
            .map(|n| node_text(n, src))
            .unwrap_or("");

        if scope == "Route"
            && matches!(
                name,
                "get"
                    | "post"
                    | "put"
                    | "patch"
                    | "delete"
                    | "options"
                    | "any"
                    | "resource"
                    | "apiResource"
            )
            && let Some(args) = node.child_by_field_name("arguments")
        {
            let mut arg_texts = Vec::new();
            let mut arg_cursor = args.walk();
            for child in args.children(&mut arg_cursor) {
                if child.kind() == "argument" {
                    arg_texts.push(node_text(child, src).trim().to_string());
                }
            }
            if let Some(raw_uri) = arg_texts.first() {
                let uri = raw_uri.trim_matches(|c| c == '\'' || c == '"').to_string();
                let handler = arg_texts
                    .get(1)
                    .cloned()
                    .unwrap_or_else(|| "Closure".to_string());
                let method = name.to_uppercase();
                let slice = infer_slice(&uri);
                let priority = infer_priority(&uri, &method);

                out.push(RouteEntry {
                    slice,
                    priority,
                    method,
                    uri,
                    handler,
                    source_file: rel_path.to_string(),
                    status: "pending".to_string(),
                });
            }
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_route_calls(child, rel_path, src, out);
    }
}

fn infer_slice(uri: &str) -> String {
    uri.trim_start_matches('/')
        .split('/')
        .find(|seg| !seg.is_empty() && *seg != "api" && *seg != "v1" && *seg != "v2")
        .unwrap_or("root")
        .to_string()
}

fn infer_priority(uri: &str, method: &str) -> u8 {
    let lower = uri.to_lowercase();
    if [
        "login", "register", "auth", "password", "sanctum", "health", "up",
    ]
    .iter()
    .any(|k| lower.contains(k))
    {
        1
    } else if method == "GET" {
        2
    } else {
        3
    }
}
