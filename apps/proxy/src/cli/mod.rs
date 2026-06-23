pub mod args;
pub mod commands;
pub mod detect;
pub mod transform;
pub mod analyze;
pub mod config;
pub mod interactive;
pub mod toon;
pub mod json;
pub mod pretty;
pub mod files;
pub mod error;

#[cfg(test)]
mod args_test;

pub use args::CliArgs;
pub use commands::Commands;
pub use error::CliError;

use anyhow::Result;

pub fn run_cli() -> Result<()> {
    let args = CliArgs::parse();
    commands::execute(args)
}
