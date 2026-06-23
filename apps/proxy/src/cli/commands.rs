use clap::Subcommand;
use crate::cli::args::CliArgs;
use crate::cli::detect::DetectArgs;
use crate::cli::transform::TransformArgs;
use crate::cli::analyze::AnalyzeArgs;
use crate::cli::config::ConfigArgs;
use anyhow::Result;

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Detect PII in input text
    Detect(DetectArgs),
    /// Transform PII in input text
    Transform(TransformArgs),
    /// Analyze PII statistics
    Analyze(AnalyzeArgs),
    /// Manage configuration
    Config(ConfigArgs),
    /// Interactive REPL for testing
    Interactive,
}

pub fn execute(args: CliArgs) -> Result<()> {
    match args.command {
        Commands::Detect(detect_args) => {
            crate::cli::detect::execute(detect_args)
        }
        Commands::Transform(transform_args) => {
            crate::cli::transform::execute(transform_args)
        }
        Commands::Analyze(analyze_args) => {
            crate::cli::analyze::execute(analyze_args)
        }
        Commands::Config(config_args) => {
            crate::cli::config::execute(config_args)
        }
        Commands::Interactive => {
            crate::cli::interactive::execute()
        }
    }
}
