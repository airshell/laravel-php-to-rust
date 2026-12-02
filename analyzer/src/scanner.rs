use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

use crate::model::{
    AnalysisSummary, CompatStatus, CompatibilityProfile, DependencyGraph, GraphEdge,
    PackageCompatibility, PhpClassInfo, ProjectAnalysis, RouteEntry,
};
use crate::php_ast::{parse_php_class, parse_php_routes};

const PROFILE_10: &str = include_str!("../../compatibility/laravel-php-10-to-rust-0.x.yaml");
const PROFILE_11: &str = include_str!("../../compatibility/laravel-php-11-to-rust-0.x.yaml");
const PROFILE_12: &str = include_str!("../../compatibility/laravel-php-12-to-rust-0.x.yaml");

pub fn load_compatibility_profile(
    profile_path: Option<&Path>,
    detected_version: &str,
) -> Result<(String, CompatibilityProfile)> {
    if let Some(path) = profile_path {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("Failed to read compatibility profile: {}", path.display()))?;
        let profile: CompatibilityProfile = serde_yaml::from_str(&raw)?;
        return Ok((path.display().to_string(), profile));
    }

    let (name, raw) = match detected_version {
        "10.x" => ("compatibility/laravel-php-10-to-rust-0.x.yaml", PROFILE_10),
        "11.x" => ("compatibility/laravel-php-11-to-rust-0.x.yaml", PROFILE_11),
        _ => ("compatibility/laravel-php-12-to-rust-0.x.yaml", PROFILE_12),
    };
    let profile: CompatibilityProfile = serde_yaml::from_str(raw)?;
    Ok((name.to_string(), profile))
}

pub fn analyze_project(
    project_dir: &Path,
    output_dir: &Path,
    profile_path: Option<&Path>,
) -> Result<ProjectAnalysis> {
    let composer_json = read_composer_json(project_dir)?;
    let detected_version = detect_laravel_version(composer_json.as_ref());
    let (profile_used, profile) = load_compatibility_profile(profile_path, &detected_version)?;

    let existing_statuses = load_existing_route_statuses(output_dir);
    let mut routes = scan_routes(project_dir, &existing_statuses)?;
    routes.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| a.slice.cmp(&b.slice))
            .then_with(|| a.uri.cmp(&b.uri))
    });

    let models = scan_php_dir(project_dir, "app/Models")?;
    let controllers = scan_php_dir(project_dir, "app/Http/Controllers")?;
    let form_requests = scan_php_dir(project_dir, "app/Http/Requests")?;
    let services = scan_php_dir(project_dir, "app/Services")?;
    let middleware = scan_php_dir(project_dir, "app/Http/Middleware")?;
    let policies = scan_php_dir(project_dir, "app/Policies")?;
    let jobs = scan_php_dir(project_dir, "app/Jobs")?;
    let events = scan_php_dir(project_dir, "app/Events")?;
    let migrations = scan_migrations(project_dir);

    let packages = analyze_packages(composer_json.as_ref(), &profile);
    let graph = build_dependency_graph(
        &routes,
        &[
            &models,
            &controllers,
            &form_requests,
            &services,
            &middleware,
            &policies,
            &jobs,
            &events,
        ],
    );

    let summary = compute_summary(
        &profile,
        &packages,
        &models,
        &controllers,
        &form_requests,
        &policies,
        &jobs,
        &events,
        &middleware,
        &migrations,
    );

    Ok(ProjectAnalysis {
        project_dir: project_dir.display().to_string(),
        detected_laravel_version: detected_version,
        profile_used,
        routes,
        models,
        controllers,
        form_requests,
        services,
        middleware,
        policies,
        jobs,
        events,
        migrations,
        packages,
        graph,
        summary,
    })
}

fn read_composer_json(project_dir: &Path) -> Result<Option<Value>> {
    let path = project_dir.join("composer.json");
    if !path.is_file() {
        return Ok(None);
    }
    let raw = fs::read_to_string(&path)?;
    Ok(Some(serde_json::from_str(&raw)?))
}

fn detect_laravel_version(composer: Option<&Value>) -> String {
    let constraint = composer
        .and_then(|c| c.get("require"))
        .and_then(|r| r.get("laravel/framework"))
        .and_then(|v| v.as_str())
        .unwrap_or("");

    if constraint.contains("10.") {
        "10.x".to_string()
    } else if constraint.contains("11.") {
        "11.x".to_string()
    } else {
        "12.x".to_string()
    }
}

fn load_existing_route_statuses(output_dir: &Path) -> BTreeMap<String, String> {
    let manifest_path = output_dir.join("migration-manifest.json");
    let Ok(raw) = fs::read_to_string(manifest_path) else {
        return BTreeMap::new();
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return BTreeMap::new();
    };

    let mut map = BTreeMap::new();
    if let Some(routes) = val.get("routes").and_then(|r| r.as_array()) {
        for r in routes {
            if let (Some(method), Some(uri), Some(status)) = (
                r.get("method").and_then(|v| v.as_str()),
                r.get("uri").and_then(|v| v.as_str()),
                r.get("status").and_then(|v| v.as_str()),
            ) {
                map.insert(format!("{method} {uri}"), status.to_string());
            }
        }
    }
    map
}

fn scan_routes(
    project_dir: &Path,
    existing_statuses: &BTreeMap<String, String>,
) -> Result<Vec<RouteEntry>> {
    let routes_dir = project_dir.join("routes");
    if !routes_dir.is_dir() {
        return Ok(Vec::new());
    }

    let mut all_routes = Vec::new();
    for entry in WalkDir::new(&routes_dir)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file() && e.path().extension().is_some_and(|x| x == "php"))
    {
        let rel = entry
            .path()
            .strip_prefix(project_dir)
            .unwrap_or(entry.path())
            .display()
            .to_string();
        let src = fs::read_to_string(entry.path())?;
        for mut route in parse_php_routes(&rel, &src)? {
            let key = format!("{} {}", route.method, route.uri);
            if let Some(prev) = existing_statuses.get(&key) {
                route.status = prev.clone();
            }
            all_routes.push(route);
        }
    }
    Ok(all_routes)
}

fn scan_php_dir(project_dir: &Path, subdir: &str) -> Result<Vec<PhpClassInfo>> {
    let target = project_dir.join(subdir);
    if !target.is_dir() {
        return Ok(Vec::new());
    }

    let mut classes = Vec::new();
    for entry in WalkDir::new(&target)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file() && e.path().extension().is_some_and(|x| x == "php"))
    {
        let rel = entry
            .path()
            .strip_prefix(project_dir)
            .unwrap_or(entry.path())
            .display()
            .to_string();
        let src = fs::read_to_string(entry.path())?;
        if let Some(info) = parse_php_class(&rel, &src)? {
            classes.push(info);
        }
    }
    classes.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(classes)
}

fn scan_migrations(project_dir: &Path) -> Vec<String> {
    let dir = project_dir.join("database/migrations");
    if !dir.is_dir() {
        return Vec::new();
    }
    let mut files: Vec<String> = WalkDir::new(&dir)
        .max_depth(1)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file() && e.path().extension().is_some_and(|x| x == "php"))
        .filter_map(|e| e.file_name().to_str().map(String::from))
        .collect();
    files.sort();
    files
}

fn analyze_packages(
    composer: Option<&Value>,
    profile: &CompatibilityProfile,
) -> Vec<PackageCompatibility> {
    let Some(req) = composer
        .and_then(|c| c.get("require"))
        .and_then(|r| r.as_object())
    else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for (pkg, ver) in req {
        if pkg == "php" || pkg.starts_with("ext-") {
            continue;
        }
        let constraint = ver.as_str().unwrap_or("*").to_string();
        if let Some(rule) = profile.packages.get(pkg) {
            out.push(PackageCompatibility {
                package: pkg.clone(),
                constraint,
                status: rule.status,
                rust_target: rule.rust_target.clone(),
                notes: rule.notes.clone(),
            });
        } else {
            out.push(PackageCompatibility {
                package: pkg.clone(),
                constraint,
                status: CompatStatus::ManualReview,
                rust_target: "Evaluate Rust crate equivalent".to_string(),
                notes: "Not in compatibility profile; audit usage in slice.".to_string(),
            });
        }
    }
    out.sort_by(|a, b| a.package.cmp(&b.package));
    out
}

fn build_dependency_graph(
    routes: &[RouteEntry],
    class_groups: &[&[PhpClassInfo]],
) -> DependencyGraph {
    let mut nodes = BTreeSet::new();
    let mut edges = Vec::new();

    let mut known_classes = BTreeMap::new();
    for group in class_groups {
        for cls in *group {
            let fqn = match &cls.namespace {
                Some(ns) => format!("{ns}\\{}", cls.name),
                None => cls.name.clone(),
            };
            nodes.insert(fqn.clone());
            known_classes.insert(fqn, cls.clone());
        }
    }

    for route in routes {
        let route_id = format!("route:{} {}", route.method, route.uri);
        nodes.insert(route_id.clone());
        for fqn in known_classes.keys() {
            let short = fqn.rsplit('\\').next().unwrap_or(fqn);
            if route.handler.contains(short) {
                edges.push(GraphEdge {
                    from: route_id.clone(),
                    to: fqn.clone(),
                    relation: "dispatches_to".to_string(),
                });
            }
        }
    }

    for (fqn, cls) in &known_classes {
        for imp in &cls.imports {
            if known_classes.contains_key(imp) {
                edges.push(GraphEdge {
                    from: fqn.clone(),
                    to: imp.clone(),
                    relation: "uses".to_string(),
                });
            }
        }
    }

    DependencyGraph {
        nodes: nodes.into_iter().collect(),
        edges,
    }
}

#[allow(clippy::too_many_arguments)]
fn compute_summary(
    profile: &CompatibilityProfile,
    packages: &[PackageCompatibility],
    models: &[PhpClassInfo],
    controllers: &[PhpClassInfo],
    form_requests: &[PhpClassInfo],
    policies: &[PhpClassInfo],
    jobs: &[PhpClassInfo],
    events: &[PhpClassInfo],
    middleware: &[PhpClassInfo],
    migrations: &[String],
) -> AnalysisSummary {
    let mut supported_features = 0;
    let mut ai_assisted_features = 0;
    let mut manual_review = 0;

    let checks = [
        ("eloquent_models", models.len()),
        ("form_requests", form_requests.len()),
        ("controllers", controllers.len()),
        ("policies", policies.len()),
        ("jobs_and_queues", jobs.len()),
        ("events_and_listeners", events.len()),
        ("middleware", middleware.len()),
        ("migrations", migrations.len()),
    ];

    for (key, count) in checks {
        if count == 0 {
            continue;
        }
        if let Some(rule) = profile.features.get(key) {
            match rule.status {
                CompatStatus::Supported => supported_features += count,
                CompatStatus::AiAssisted => ai_assisted_features += count,
                CompatStatus::ManualReview | CompatStatus::Unsupported => manual_review += count,
            }
        }
    }

    let unsupported_packages = packages
        .iter()
        .filter(|p| p.status == CompatStatus::Unsupported)
        .count();

    AnalysisSummary {
        supported_features,
        ai_assisted_features,
        manual_review,
        unsupported_packages,
    }
}
