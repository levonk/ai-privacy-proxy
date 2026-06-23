#[cfg(test)]
mod tests {
    use clap::Parser;
    use crate::cli::args::CliArgs;
    use crate::cli::commands::Commands;

    #[test]
    fn test_parse_detect_command() {
        let args = CliArgs::try_parse_from(&["ai-privacy-proxy", "detect", "--input", "test"]).unwrap();
        match args.command {
            Commands::Detect(detect_args) => {
                assert_eq!(detect_args.input, Some("test".to_string()));
            }
            _ => panic!("Expected Detect command"),
        }
    }

    #[test]
    fn test_parse_transform_command() {
        let args = CliArgs::try_parse_from(&["ai-privacy-proxy", "transform", "--input", "test", "--mode", "hash"]).unwrap();
        match args.command {
            Commands::Transform(transform_args) => {
                assert_eq!(transform_args.input, Some("test".to_string()));
                assert_eq!(transform_args.mode, "hash");
            }
            _ => panic!("Expected Transform command"),
        }
    }

    #[test]
    fn test_parse_analyze_command() {
        let args = CliArgs::try_parse_from(&["ai-privacy-proxy", "analyze", "--input", "test"]).unwrap();
        match args.command {
            Commands::Analyze(analyze_args) => {
                assert_eq!(analyze_args.input, Some("test".to_string()));
            }
            _ => panic!("Expected Analyze command"),
        }
    }

    #[test]
    fn test_parse_config_command() {
        let args = CliArgs::try_parse_from(&["ai-privacy-proxy", "config", "show"]).unwrap();
        match args.command {
            Commands::Config(_config_args) => {
                // Just verify it's a Config command
            }
            _ => panic!("Expected Config command"),
        }
    }

    #[test]
    fn test_parse_interactive_command() {
        let args = CliArgs::try_parse_from(&["ai-privacy-proxy", "interactive"]).unwrap();
        match args.command {
            Commands::Interactive => {
                // Success
            }
            _ => panic!("Expected Interactive command"),
        }
    }
}
