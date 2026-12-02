mod model;
mod output;
mod php_ast;
mod scanner;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "laravel-rust-migrate",
    version,
    about = "Static PHP AST analyzer & migration manifest generator for Laravel PHP -> Laravel for Rust"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Analyze a Laravel PHP codebase and generate migration manifests and compatibility reports
    Analyze {
        /// Path to the legacy Laravel PHP project
        project_dir: PathBuf,

        /// Directory where generated artifacts will be written
        #[arg(short, long, default_value = ".migration")]
        output_dir: PathBuf,

        /// Optional path to a custom compatibility YAML profile
        #[arg(short, long)]
        profile: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Analyze {
            project_dir,
            output_dir,
            profile,
        } => {
            let analysis = scanner::analyze_project(&project_dir, &output_dir, profile.as_deref())?;
            output::write_artifacts(&analysis, &output_dir)?;
            output::print_terminal_summary(&analysis, &output_dir);
        }
    }

    Ok(())
}
