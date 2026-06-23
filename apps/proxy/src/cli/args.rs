use clap::Parser;
use crate::cli::commands::Commands;

#[derive(Parser, Debug)]
#[command(name = "ai-privacy-proxy")]
#[command(about = "AI Privacy Proxy - PII detection and transformation tool", long_about = None)]
pub struct CliArgs {
    #[command(subcommand)]
    pub command: Commands,
}

impl CliArgs {
    pub fn parse() -> Self {
        <Self as Parser>::parse()
    }
}
