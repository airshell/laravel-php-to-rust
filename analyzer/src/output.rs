use anyhow::Result;
use serde_json::json;
use std::fs;
use std::path::Path;

use crate::model::{CompatStatus, ProjectAnalysis};

pub fn write_artifacts(analysis: &ProjectAnalysis, output_dir: &Path) -> Result<()> {
    fs::create_dir_all(output_dir)?;

    let manifest = json!({
        "project_dir": analysis.project_dir,
        "detected_laravel_version": analysis.detected_laravel_version,
        "profile_used": analysis.profile_used,
        "total_routes": analysis.routes.len(),
        "total_models": analysis.models.len(),
        "total_controllers": analysis.controllers.len(),
        "total_migrations": analysis.migrations.len(),
        "models": analysis.models,
        "controllers": analysis.controllers,
        "form_requests": analysis.form_requests,
        "services": analysis.services,
        "middleware": analysis.middleware,
        "policies": analysis.policies,
        "jobs": analysis.jobs,
        "events": analysis.events,
        "migrations": analysis.migrations,
        "routes": analysis.routes,
    });
    fs::write(
        output_dir.join("migration-manifest.json"),
        serde_json::to_string_pretty(&manifest)?,
    )?;

    fs::write(
        output_dir.join("dependency-graph.json"),
        serde_json::to_string_pretty(&analysis.graph)?,
    )?;

    fs::write(
        output_dir.join("package-compatibility.json"),
        serde_json::to_string_pretty(&analysis.packages)?,
    )?;

    fs::write(
        output_dir.join("migration-report.md"),
        render_markdown_report(analysis),
    )?;

    Ok(())
}

fn render_markdown_report(a: &ProjectAnalysis) -> String {
    let mut out = String::new();
    out.push_str("# Laravel PHP → Laravel for Rust Migration Report\n\n");
    out.push_str(&format!("- **Project:** `{}`\n", a.project_dir));
    out.push_str(&format!(
        "- **Detected Laravel Version:** `{}`\n",
        a.detected_laravel_version
    ));
    out.push_str(&format!(
        "- **Compatibility Profile:** `{}`\n\n",
        a.profile_used
    ));

    out.push_str("## Inventory\n\n");
    out.push_str("| Component | Count |\n| --- | ---: |\n");
    out.push_str(&format!("| Routes | {} |\n", a.routes.len()));
    out.push_str(&format!("| Models | {} |\n", a.models.len()));
    out.push_str(&format!("| Controllers | {} |\n", a.controllers.len()));
    out.push_str(&format!("| Form Requests | {} |\n", a.form_requests.len()));
    out.push_str(&format!("| Services | {} |\n", a.services.len()));
    out.push_str(&format!("| Middleware | {} |\n", a.middleware.len()));
    out.push_str(&format!("| Policies | {} |\n", a.policies.len()));
    out.push_str(&format!("| Jobs | {} |\n", a.jobs.len()));
    out.push_str(&format!("| Events | {} |\n", a.events.len()));
    out.push_str(&format!("| Migrations | {} |\n", a.migrations.len()));
    out.push_str(&format!("| Composer Packages | {} |\n\n", a.packages.len()));

    out.push_str("## Compatibility Summary\n\n");
    out.push_str(&format!(
        "- **Supported features:** {}\n- **AI-assisted features:** {}\n- **Manual review:** {}\n- **Unsupported packages:** {}\n\n",
        a.summary.supported_features,
        a.summary.ai_assisted_features,
        a.summary.manual_review,
        a.summary.unsupported_packages
    ));

    if !a.packages.is_empty() {
        out.push_str("## Composer Packages\n\n");
        out.push_str("| Package | Constraint | Status | Rust Target | Notes |\n| --- | --- | --- | --- | --- |\n");
        for p in &a.packages {
            let status = match p.status {
                CompatStatus::Supported => "supported",
                CompatStatus::AiAssisted => "ai_assisted",
                CompatStatus::ManualReview => "manual_review",
                CompatStatus::Unsupported => "unsupported",
            };
            out.push_str(&format!(
                "| `{}` | `{}` | `{}` | {} | {} |\n",
                p.package, p.constraint, status, p.rust_target, p.notes
            ));
        }
    }

    out
}

pub fn print_terminal_summary(a: &ProjectAnalysis, output_dir: &Path) {
    println!("Laravel Project Analysis");
    println!("========================");
    println!("Profile: {}\n", a.profile_used);
    println!("{:<22} {:>4}", "Routes", a.routes.len());
    println!("{:<22} {:>4}", "Models", a.models.len());
    println!("{:<22} {:>4}", "Controllers", a.controllers.len());
    println!("{:<22} {:>4}", "Form Requests", a.form_requests.len());
    println!("{:<22} {:>4}", "Services", a.services.len());
    println!("{:<22} {:>4}", "Middleware", a.middleware.len());
    println!("{:<22} {:>4}", "Policies", a.policies.len());
    println!("{:<22} {:>4}", "Jobs", a.jobs.len());
    println!("{:<22} {:>4}", "Events", a.events.len());
    println!("{:<22} {:>4}", "Migrations", a.migrations.len());
    println!("{:<22} {:>4}\n", "Composer Packages", a.packages.len());

    println!("Analysis:");
    println!(
        "  {:<24} {:>4}",
        "Supported features", a.summary.supported_features
    );
    println!(
        "  {:<24} {:>4}",
        "AI-assisted features", a.summary.ai_assisted_features
    );
    println!("  {:<24} {:>4}", "Manual review", a.summary.manual_review);
    println!(
        "  {:<24} {:>4}\n",
        "Unsupported packages", a.summary.unsupported_packages
    );

    println!("Generated in {}:", output_dir.display());
    println!("  migration-manifest.json");
    println!("  dependency-graph.json");
    println!("  package-compatibility.json");
    println!("  migration-report.md");
}
