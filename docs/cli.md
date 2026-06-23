# AI Privacy Proxy CLI Documentation

## Overview

The AI Privacy Proxy CLI provides command-line access to PII detection and transformation capabilities, enabling rapid testing, manual usage, and AI coding tool integration when the HTTP proxy is not available.

## Installation

The CLI is built as part of the main `ai-privacy-proxy` binary. Build the project with:

```bash
cargo build --release
```

The binary will be available at `target/release/ai-privacy-proxy`.

## Usage

### General Syntax

```bash
ai-privacy-proxy cli <command> [options]
```

Or run commands directly:

```bash
ai-privacy-proxy <command> [options]
```

### Available Commands

#### `detect` - Detect PII in input text

Detect personally identifiable information (PII) in text input.

```bash
ai-privacy-proxy detect [OPTIONS]
```

**Options:**
- `-i, --input <TEXT>` - Input text to analyze for PII
- `-f, --file <PATH>` - Input file to read
- `-F, --format <FORMAT>` - Output format (json, toon, pretty) [default: pretty]
- `-o, --output <PATH>` - Output file

**Examples:**

```bash
# Detect PII in text input
ai-privacy-proxy detect --input "My email is john@example.com"

# Detect PII from file
ai-privacy-proxy detect --file input.txt

# Output in JSON format
ai-privacy-proxy detect --input "My SSN is 123-45-6789" --format json

# Save output to file
ai-privacy-proxy detect --input "My phone is 555-1234" --output results.txt
```

#### `transform` - Transform PII in input text

Transform PII in text using various transformation modes.

```bash
ai-privacy-proxy transform [OPTIONS]
```

**Options:**
- `-i, --input <TEXT>` - Input text to transform
- `-f, --file <PATH>` - Input file to read
- `-m, --mode <MODE>` - Transformation mode (mask, hash, redact, perturb) [default: mask]
- `-F, --format <FORMAT>` - Output format (json, toon, pretty) [default: pretty]
- `-o, --output <PATH>` - Output file

**Transformation Modes:**
- `mask` - Replace PII with asterisks (e.g., `***@example.com`)
- `hash` - Replace PII with hash values
- `redact` - Remove PII entirely
- `perturb` - Perturb PII values (e.g., for dates)

**Examples:**

```bash
# Transform PII with masking
ai-privacy-proxy transform --input "My email is john@example.com" --mode mask

# Transform PII with hashing
ai-privacy-proxy transform --input "My SSN is 123-45-6789" --mode hash

# Transform from file
ai-privacy-proxy transform --file input.txt --mode redact

# Output in TOON format for AI consumption
ai-privacy-proxy transform --input "My phone is 555-1234" --mode mask --format toon
```

#### `analyze` - Analyze PII statistics

Analyze PII statistics in text input.

```bash
ai-privacy-proxy analyze [OPTIONS]
```

**Options:**
- `-i, --input <TEXT>` - Input text to analyze
- `-f, --file <PATH>` - Input file to read
- `-F, --format <FORMAT>` - Output format (json, toon, pretty) [default: pretty]
- `-o, --output <PATH>` - Output file

**Examples:**

```bash
# Analyze PII statistics
ai-privacy-proxy analyze --input "My email is john@example.com and my phone is 555-1234"

# Analyze from file
ai-privacy-proxy analyze --file input.txt

# Output statistics in JSON
ai-privacy-proxy analyze --input "My SSN is 123-45-6789" --format json
```

#### `config` - Manage configuration

Manage AI Privacy Proxy configuration.

```bash
ai-privacy-proxy config <subcommand> [OPTIONS]
```

**Subcommands:**
- `show` - Show current configuration
- `validate` - Validate configuration
- `set <key> <value>` - Set configuration value
- `get <key>` - Get configuration value

**Examples:**

```bash
# Show current configuration
ai-privacy-proxy config show

# Validate configuration
ai-privacy-proxy config validate

# Set configuration value
ai-privacy-proxy config set detection.confidence_threshold 0.9

# Get configuration value
ai-privacy-proxy config get detection.confidence_threshold
```

#### `interactive` - Interactive REPL for testing

Start an interactive REPL for testing PII detection and transformation.

```bash
ai-privacy-proxy interactive
```

**Interactive Commands:**
- `detect <text>` - Detect PII in text
- `transform <text>` - Transform PII in text
- `analyze <text>` - Analyze PII statistics
- `config show` - Show configuration
- `help` - Show help message
- `quit` - Exit interactive mode

**Examples:**

```bash
# Start interactive mode
ai-privacy-proxy interactive

# In interactive mode:
> detect My email is john@example.com
> transform My SSN is 123-45-6789
> help
> quit
```

## Output Formats

### Pretty Format (default)

Human-readable output with formatted text and statistics.

```
PII Detection Results
=====================

Detected Entities:
  1. EMAIL_ADDRESS (confidence: 95.00%)
     Text: "john@example.com"
     Position: 12-27

Statistics:
  Total entities: 1
  By type:
    - EMAIL_ADDRESS: 1
```

### JSON Format

Machine-readable JSON output for programmatic use.

```json
{
  "success": true,
  "data": {
    "pii_entities": [
      {
        "entity_type": "EMAIL_ADDRESS",
        "text": "john@example.com",
        "start": 12,
        "end": 27,
        "confidence": 0.95
      }
    ],
    "transformed_text": null,
    "statistics": {
      "total_entities": 1,
      "by_type": {
        "EMAIL_ADDRESS": 1
      }
    }
  },
  "error": null
}
```

### TOON Format

Structured output optimized for AI consumption.

```json
{
  "version": "1.0",
  "timestamp": "2024-06-22T12:00:00Z",
  "data": {
    "pii_entities": [
      {
        "entity_type": "EMAIL_ADDRESS",
        "text": "john@example.com",
        "start": 12,
        "end": 27,
        "confidence": 0.95
      }
    ],
    "transformed_text": null,
    "statistics": {
      "total_entities": 1,
      "by_type": {
        "EMAIL_ADDRESS": 1
      }
    }
  }
}
```

## Error Handling

The CLI provides helpful error messages for common issues:

- **Invalid input**: Clear message about what's wrong
- **File errors**: Specific file path and error details
- **Configuration errors**: Validation errors with suggestions
- **Transformation errors**: Details about what went wrong

## Security Considerations

- The CLI does not log sensitive input data
- File paths are validated to prevent directory traversal
- Configuration files are handled securely
- PII is not included in output unless explicitly requested

## Examples

### Complete Workflow

```bash
# Detect PII in a file
ai-privacy-proxy detect --file document.txt --format json --output detected.json

# Transform PII with masking
ai-privacy-proxy transform --file document.txt --mode mask --output transformed.txt

# Analyze statistics
ai-privacy-proxy analyze --file document.txt --format pretty --output stats.txt
```

### Interactive Testing

```bash
# Start interactive mode
ai-privacy-proxy interactive

# Test various inputs
> detect My name is John Doe and my email is john@example.com
> transform My SSN is 123-45-6789
> analyze My phone number is 555-1234 and my email is test@example.com
> quit
```

## Integration with AI Tools

The CLI is designed to work seamlessly with AI coding tools:

1. **TOON Format**: Use `--format toon` for AI-optimized output
2. **JSON Format**: Use `--format json` for structured data
3. **File I/O**: Read from and write to files for batch processing
4. **Exit Codes**: Standard exit codes for scripting

## Troubleshooting

### Build Issues

If you encounter build issues:

```bash
# Clean and rebuild
cargo clean
cargo build --release
```

### Runtime Issues

If you encounter runtime issues:

```bash
# Check version
ai-privacy-proxy version

# Validate configuration
ai-privacy-proxy config validate

# Run with debug logging
RUST_LOG=debug ai-privacy-proxy detect --input "test"
```

## Additional Help

For more information:

```bash
# Show general help
ai-privacy-proxy help

# Show command-specific help
ai-privacy-proxy detect --help
ai-privacy-proxy transform --help
ai-privacy-proxy analyze --help
ai-privacy-proxy config --help
ai-privacy-proxy interactive --help
```
