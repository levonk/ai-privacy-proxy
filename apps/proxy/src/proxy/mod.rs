pub mod framework;
pub mod server;
pub mod request;
pub mod response;
pub mod forward;
pub mod streaming;
pub mod health;
pub mod metrics;
pub mod config;
pub mod error;
pub mod logging;
pub mod pool;
pub mod toon;

#[cfg(test)]
mod integration_test;

use anyhow::Result;

pub async fn run_proxy() -> Result<()> {
    println!("AI Privacy Proxy Server");
    println!("Starting HTTP proxy on port 9090");
    Ok(())
}