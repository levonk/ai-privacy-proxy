use ai_privacy_proxy::cli::run_cli;
use ai_privacy_proxy::proxy::run_proxy;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Parse command line arguments
    let args: Vec<String> = std::env::args().collect();
    
    match args.get(1).map(|s| s.as_str()) {
        Some("proxy") | Some("serve") => {
            // Run as HTTP proxy
            run_proxy().await
        }
        Some("cli") => {
            // Run as CLI tool with clap
            run_cli()
        }
        Some("version") | Some("--version") | Some("-v") => {
            println!("ai-privacy-proxy {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("help") | Some("--help") | Some("-h") | None => {
            println!("AI Privacy Proxy - Multi-stage PII detection and transformation service");
            println!();
            println!("Usage:");
            println!("  ai-privacy-proxy proxy       Run as HTTP proxy server");
            println!("  ai-privacy-proxy cli         Run as CLI tool");
            println!("  ai-privacy-proxy version     Show version");
            println!("  ai-privacy-proxy help        Show this help");
            println!();
            println!("CLI Commands (use 'ai-privacy-proxy cli <command> --help' for details):");
            println!("  detect      Detect PII in text");
            println!("  transform   Transform PII in text");
            println!("  analyze     Analyze PII statistics");
            println!("  config      Manage configuration");
            println!("  interactive Interactive REPL for testing");
            Ok(())
        }
        Some(_cmd) => {
            // Try to run as CLI command directly
            run_cli()
        }
    }
}