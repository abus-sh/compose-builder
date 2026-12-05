use anyhow::Result;
use clap::Parser;
use compose_builder::{builder::build_services, collect::collect_files};
use env_logger::Env;

/// Generate compose2nix modules from compose files
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Root directory that contains all compose files
    #[arg(default_value = "compose")]
    directory: String,

    /// Name of the project for compose2nix
    #[arg(short, long)]
    project: String,

    /// Directory to write nix files to
    #[arg(short, long, default_value = "output")]
    output_dir: String,
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(Env::default().default_filter_or("warn")).init();

    let args = Args::parse();

    std::fs::create_dir(&args.output_dir).unwrap();

    let files = collect_files(&args.directory)?;
    build_services(&files, &args.project, &args.output_dir);

    Ok(())
}
