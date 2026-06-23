# Configuration Guide

This guide explains how to configure the AI Privacy Proxy service for PII detection and transformation.

## Overview

The AI Privacy Proxy uses a YAML or JSON configuration file to control its behavior. The configuration system supports:

- **File-based configuration**: Load from YAML or JSON files
- **Environment variables**: Override settings with environment variables
- **Configuration merging**: Combine multiple configuration files
- **Hot-reload**: Reload configuration without service restart
- **Validation**: Automatic validation of configuration values

## Configuration File Location

The proxy looks for configuration files in the following order:

1. `config.yaml` or `config.yml` in the current directory
2. `config.json` in the current directory
3. `/etc/privacy-proxy/config.yaml` (system-wide)
4. Falls back to default configuration if no file is found

## Quick Start

### Minimal Configuration

For basic PII detection and redaction, use the minimal configuration:

```yaml
server:
  host: "127.0.0.1"
  port: 8080

logging:
  level: "info"
  log_pii_content: false

transformation:
  default_mode: "RedactSameLength"

confidence:
  min_confidence: 0.5
```

### Using Environment Variables

Override configuration with environment variables:

```bash
export PRIVACY_PROXY_SERVER_HOST=0.0.0.0
export PRIVACY_PROXY_SERVER_PORT=9000
export PRIVACY_PROXY_LOGGING_LEVEL=debug
export PRIVACY_PROXY_CONFIDENCE_MIN_CONFIDENCE=0.7
```

## Configuration Sections

### Server Configuration

Controls the HTTP server behavior.

```yaml
server:
  host: "127.0.0.1"          # Server host address
  port: 8080                 # Server port (1-65535)
  max_body_size: 10485760    # Max request body size in bytes (default: 10MB)
  timeout_secs: 30           # Request timeout in seconds
```

**Security Notes:**
- Use `0.0.0.0` to listen on all interfaces (ensure firewall rules)
- Use `127.0.0.1` for localhost-only access
- Adjust `max_body_size` based on your expected payload sizes

### Logging Configuration

Controls logging behavior and output.

```yaml
logging:
  level: "info"              # Log level: trace, debug, info, warn, error
  console: true             # Log to stdout
  file_path: null           # Optional log file path
  log_pii_content: false    # WARNING: May expose sensitive data
```

**Log Levels:**
- `trace`: Most verbose, includes all details
- `debug`: Debug information
- `info`: General operational information (default)
- `warn`: Warning messages
- `error`: Error messages only

**Security Warning:**
- **Never** set `log_pii_content: true` in production
- This option logs actual PII content, which may violate privacy regulations
- Only use for debugging in development environments

### Transformation Configuration

Defines how PII entities are transformed/redacted.

```yaml
transformation:
  pii_configs:              # Per-PII-type transformation settings
    Email:
      mode: "RedactSameLength"
      params:
        char: "*"
    Phone:
      mode: "MaskFirstLast"
      params:
        first: 3
        last: 4
        mask_char: "*"
  default_mode: "RedactSameLength"  # Default for unconfigured PII types
```

**Transformation Modes:**

1. **LeaveAlone**: No transformation
2. **HashSubstitution**: Replace with hash placeholder
3. **RedactSameLength**: Replace with same-length asterisks
4. **RedactFixedLength**: Replace with fixed-length asterisks
5. **MaskFirstLast**: Show first/last characters, mask middle
6. **DatePerturbation**: Perturb dates while preserving year
7. **CustomPattern**: Custom regex-based replacement

**Example Configurations:**

```yaml
# Email hashing
Email:
  mode: "HashSubstitution"
  params:
    algorithm: "sha256"      # sha256 or md5
    prefix: "EMAIL_"

# Phone masking
Phone:
  mode: "MaskFirstLast"
  params:
    first: 3                # Show first 3 digits
    last: 4                 # Show last 4 digits
    mask_char: "*"

# SSN redaction
SSN:
  mode: "RedactFixedLength"
  params:
    char: "*"
    length: 11              # Always 11 characters

# Date perturbation
Date:
  mode: "DatePerturbation"
  params:
    preserve_year: true     # Keep the year
    max_days: 30           # Max days to perturb
```

### Confidence Thresholds

Controls the minimum confidence scores for PII detection.

```yaml
confidence:
  min_confidence: 0.5       # Minimum confidence (0.0-1.0)
  high_confidence: 0.8      # High confidence threshold (0.0-1.0)
  pii_type_thresholds:      # Per-PII-type thresholds
    SSN: 0.9
    CreditCard: 0.85
    Email: 0.7
```

**Guidelines:**
- Higher thresholds reduce false positives but may miss some PII
- Lower thresholds catch more PII but increase false positives
- Set stricter thresholds for sensitive PII types (SSN, CreditCard)
- Adjust based on your specific use case and requirements

### Context Rules

Enables context-aware PII detection for improved accuracy.

```yaml
context:
  enabled: true              # Enable context-aware detection
  context_window: 100       # Context window size in characters
  sensitive_keywords:        # Keywords indicating higher sensitivity
    - "password"
    - "secret"
    - "confidential"
  safe_keywords:             # Keywords indicating false positives
    - "example"
    - "test"
    - "demo"
  pii_context_rules:         # Per-PII-type context rules
    Email:
      required_context: ["@"]
      forbidden_context: ["example.com", "test.com"]
      boost_keywords: ["email", "contact"]
```

**Context Rules Benefits:**
- Reduces false positives by considering surrounding text
- Improves detection accuracy for ambiguous cases
- Allows domain-specific customization

### Hot-Reload Configuration

Enables automatic configuration reloading without service restart.

```yaml
hot_reload:
  enabled: true              # Enable hot-reload
  poll_interval_secs: 5     # Polling interval in seconds
  debounce_ms: 1000         # Debounce delay in milliseconds
  watch_paths:               # Files to watch for changes
    - "/etc/privacy-proxy/config.yaml"
    - "/etc/privacy-proxy/overrides.yaml"
```

**Hot-Reload Benefits:**
- Update configuration without service restart
- Apply changes with zero downtime
- Useful for A/B testing configuration changes

**Caveats:**
- Invalid configurations will not be applied
- Changes are applied atomically (all-or-nothing)
- Monitor logs for reload success/failure

### Model Configuration

Path to the ML model configuration file.

```yaml
model_config_path: "config/model.yaml"
```

## Configuration Merging

You can merge multiple configuration files. Later files override earlier ones:

```bash
# Load base configuration, then override with environment-specific config
privacy-proxy --config config/base.yaml --config config/production.yaml
```

Or programmatically:

```rust
use ai_privacy_proxy::config::ConfigMerger;

let merged = ConfigMerger::merge_with_overrides(
    Path::new("config/base.yaml"),
    &[Path::new("config/production.yaml")]
)?;
```

## Environment Variables

All configuration values can be overridden with environment variables using the `PRIVACY_PROXY_` prefix:

```bash
# Server configuration
export PRIVACY_PROXY_SERVER_HOST=0.0.0.0
export PRIVACY_PROXY_SERVER_PORT=9000
export PRIVACY_PROXY_SERVER_MAX_BODY_SIZE=52428800
export PRIVACY_PROXY_SERVER_TIMEOUT_SECS=60

# Logging configuration
export PRIVACY_PROXY_LOGGING_LEVEL=debug
export PRIVACY_PROXY_LOGGING_CONSOLE=true
export PRIVACY_PROXY_LOGGING_FILE_PATH=/var/log/proxy.log
export PRIVACY_PROXY_LOGGING_LOG_PII_CONTENT=false

# Confidence configuration
export PRIVACY_PROXY_CONFIDENCE_MIN_CONFIDENCE=0.7
export PRIVACY_PROXY_CONFIDENCE_HIGH_CONFIDENCE=0.9

# Context configuration
export PRIVACY_PROXY_CONTEXT_ENABLED=true
export PRIVACY_PROXY_CONTEXT_CONTEXT_WINDOW=200

# Hot-reload configuration
export PRIVACY_PROXY_HOT_RELOAD_ENABLED=true
export PRIVACY_PROXY_HOT_RELOAD_POLL_INTERVAL_SECS=10
export PRIVACY_PROXY_HOT_RELOAD_DEBOUNCE_MS=2000

# Model configuration
export PRIVACY_PROXY_MODEL_CONFIG_PATH=/etc/proxy/model.yaml
```

## Example Configurations

### Development Configuration

```yaml
server:
  host: "localhost"
  port: 3000

logging:
  level: "debug"
  log_pii_content: true  # OK for development

confidence:
  min_confidence: 0.3  # Lower threshold for testing

hot_reload:
  enabled: true
  poll_interval_secs: 2  # Faster reload
```

### Production Configuration

```yaml
server:
  host: "0.0.0.0"
  port: 8080

logging:
  level: "info"
  file_path: "/var/log/privacy-proxy/production.log"
  log_pii_content: false  # NEVER enable in production

confidence:
  min_confidence: 0.6
  high_confidence: 0.85

hot_reload:
  enabled: true
  poll_interval_secs: 30  # Less frequent
```

### GDPR-Compliant Configuration

```yaml
server:
  host: "0.0.0.0"
  port: 8080

logging:
  level: "warn"
  log_pii_content: false  # GDPR requirement

transformation:
  pii_configs:
    Email:
      mode: "HashSubstitution"
      params:
        algorithm: "sha256"
    SSN:
      mode: "RedactFixedLength"
      params:
        length: 11

confidence:
  min_confidence: 0.7  # Higher threshold for GDPR
  pii_type_thresholds:
    SSN: 0.95
    CreditCard: 0.9
```

## Configuration Validation

The proxy automatically validates configuration on load. Common validation errors:

- **Invalid port**: Port must be 1-65535
- **Invalid log level**: Must be one of: trace, debug, info, warn, error
- **Invalid confidence**: Must be between 0.0 and 1.0
- **Missing watch paths**: Hot-reload enabled but no paths specified
- **Invalid context window**: Must be between 1 and 10000

## Security Best Practices

1. **File Permissions**
   - Set restrictive permissions on configuration files: `chmod 600 config.yaml`
   - Store sensitive configurations in protected directories

2. **Logging**
   - Never enable `log_pii_content` in production
   - Use appropriate log levels (info or warn in production)
   - Rotate logs regularly and secure log storage

3. **Network**
   - Use firewall rules to restrict access
   - Consider using TLS for production deployments
   - Bind to specific interfaces rather than 0.0.0.0 when possible

4. **Validation**
   - Always validate configuration before deployment
   - Use configuration examples as templates
   - Test configuration changes in staging first

## Troubleshooting

### Configuration Not Loading

```bash
# Check if configuration file exists
ls -la config.yaml

# Validate YAML syntax
python -c "import yaml; yaml.safe_load(open('config.yaml'))"

# Check file permissions
ls -l config.yaml
```

### Hot-Reload Not Working

1. Ensure `hot_reload.enabled` is set to `true`
2. Verify `watch_paths` includes your configuration file
3. Check logs for reload errors
4. Ensure file system supports file modification events

### Invalid Configuration Errors

1. Review the error message for specific validation failures
2. Check value ranges (ports, confidence scores, etc.)
3. Verify required fields are present
4. Use the provided example configurations as reference

## Additional Resources

- **Example Configurations**: See `config/examples/` directory
- **JSON Schema**: Use `ConfigSchema::generate_json_schema()` for validation
- **API Documentation**: See inline Rust documentation for detailed API reference
