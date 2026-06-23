use anyhow::Result;
use std::io::{self, Write};

pub fn execute() -> Result<()> {
    println!("AI Privacy Proxy - Interactive Mode");
    println!("Type 'help' for available commands, 'quit' to exit");
    println!();

    loop {
        print!("> ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        let input = input.trim();
        
        if input.is_empty() {
            continue;
        }

        match input {
            "quit" | "exit" | "q" => {
                println!("Goodbye!");
                break;
            }
            "help" | "h" => {
                print_help();
            }
            _ => {
                println!("Unknown command: '{}'. Type 'help' for available commands.", input);
            }
        }
    }

    Ok(())
}

fn print_help() {
    println!("Available commands:");
    println!("  detect <text>    - Detect PII in text");
    println!("  transform <text> - Transform PII in text");
    println!("  analyze <text>   - Analyze PII statistics");
    println!("  config show      - Show configuration");
    println!("  help             - Show this help message");
    println!("  quit             - Exit interactive mode");
}
