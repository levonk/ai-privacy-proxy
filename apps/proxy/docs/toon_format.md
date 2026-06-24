# TOON Format Integration

## Overview

The AI Privacy Proxy supports TOON (Token-Oriented Object Notation) format for AI-optimized output. TOON provides approximately 40% token savings compared to JSON while maintaining the same data model, making it ideal for AI coding tool integration.

## What is TOON?

TOON is a line-oriented, indentation-based text format that encodes the JSON data model with explicit structure and minimal quoting. Key features:

- **Token Efficiency**: Saves ~40% tokens compared to JSON
- **Human-Readable**: Clear, structured format
- **Spec-Compliant**: Follows the official TOON specification v3.0
- **Flexible**: Supports multiple delimiters (comma, tab, pipe)
- **Key Folding**: Optional optimization for nested structures

## Usage

### CLI Output

The CLI supports TOON output with three formatting options:

```bash
# Default TOON format
ai-privacy-proxy detect --format toon input.txt

# Compact TOON format (no indentation, key folding enabled)
ai-privacy-proxy detect --format toon-compact input.txt

# Pretty TOON format (4-space indentation)
ai-privacy-proxy detect --format toon-pretty input.txt
```

### HTTP Endpoint

The proxy provides an optional TOON format endpoint:

```http
POST /api/v1/toon?format=compact&key_folding=true&flatten_depth=3
Content-Type: application/json

{
  "entities": [...],
  "metadata": {...},
  "statistics": {...}
}
```

Query Parameters:
- `format`: `default`, `compact`, or `pretty`
- `key_folding`: Enable key folding (optional)
- `flatten_depth`: Maximum depth for key folding (optional)

### Programmatic Usage

```rust
use ai_privacy_proxy::toon::{ToonFormatter, ToonConfig};

// Default formatting
let formatter = ToonFormatter::new();
let toon_string = formatter.format(detection_result)?;

// Compact formatting
let compact_formatter = ToonFormatter::with_config(ToonConfig::compact());
let compact_string = compact_formatter.format(detection_result)?;

// Custom configuration
let custom_config = ToonConfig::default()
    .with_delimiter(Delimiter::Tab)
    .with_indent(Indent::Spaces(4))
    .with_key_folding(true)
    .with_flatten_depth(5);
let custom_formatter = ToonFormatter::with_config(custom_config);
let custom_string = custom_formatter.format(detection_result)?;
```

## Configuration Options

### Delimiter Options

- `Comma`: Default delimiter for array values
- `Tab`: Tab-delimited format
- `Pipe`: Pipe-delimited format

### Indentation Options

- `Spaces(0)`: No indentation (compact)
- `Spaces(2)`: 2-space indentation (default)
- `Spaces(4)`: 4-space indentation (pretty)

### Key Folding

Key folding collapses single-key object chains into dotted paths to reduce tokens:

**Without key folding:**
```toon
results:
  metadata:
    model_version: "1.0.0"
    timestamp: "2024-01-01T00:00:00Z"
```

**With key folding:**
```toon
results.metadata.model_version: "1.0.0"
results.metadata.timestamp: "2024-01-01T00:00:00Z"
```

## TOON Output Structure

### Example Output

```toon
format_version: "1.0"
timestamp: "2024-06-23T17:00:00Z"
results:
  entities[2]{pii_type,start,end,confidence,value,transformation}:
    EMAIL,0,19,0.95,alice@example.com,
    PHONE,25,35,0.88,555-123-4567,
  metadata:
    model_version: "1.0.0"
    timestamp: "2024-06-23T17:00:00Z"
    processing_time_ms: 15
    text_length: 35
    entity_count: 2
    cache_hit: false
  statistics[2]{pii_type,count,avg_confidence,max_confidence,min_confidence}:
    EMAIL,1,0.95,0.95,0.95
    PHONE,1,0.88,0.88,0.88
```

### Field Descriptions

- `format_version`: TOON output format version
- `timestamp`: When the TOON output was generated
- `results.entities`: Array of detected PII entities
- `results.metadata`: Detection process metadata
- `results.statistics`: Statistics by PII type

## Validation

TOON output can be validated using the provided validation functions:

```rust
use ai_privacy_proxy::toon::validation;

// Validate with strict mode
validate_toon_output(&toon_string)?;

// Validate without strict mode
validate_toon_output_with_options(&toon_string, false, true)?;

// Quick validity check
if is_valid_toon(&toon_string) {
    println!("Valid TOON output");
}
```

## Examples

See the `examples/toon/` directory for example TOON outputs:

- `simple_detection.toon`: Basic detection result
- `compact_detection.toon`: Compact format example
- `empty_detection.toon`: Empty result example

## Benefits

### Token Savings

TOON provides significant token savings for AI consumption:

- **JSON**: ~16 tokens for simple object
- **TOON**: ~13 tokens for same object (18.75% savings)
- **Complex structures**: Up to 40% savings with key folding

### AI Tool Integration

TOON is optimized for AI coding tools:

- Minimal quoting reduces token count
- Clear structure aids parsing
- Compatible with serde serialization
- Supports streaming for large datasets

## Performance

TOON serialization is efficient and fast:

- **Small datasets**: < 1ms serialization time
- **Large datasets**: Linear scaling with data size
- **Memory**: Minimal overhead compared to JSON
- **Validation**: Fast strict-mode validation

## Security Considerations

- TOON output does not expose sensitive information beyond what's in the detection result
- Validation ensures format correctness before use
- No PII is logged in TOON serialization events
- Secure handling of TOON configuration

## References

- [TOON Specification](https://github.com/toon-format/spec)
- [TOON Rust Implementation](https://github.com/toon-format/toon-rust)
- [TOON on crates.io](https://crates.io/crates/toon-format)
