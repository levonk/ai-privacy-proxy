# TUI Analytics Interface

## Overview

The Terminal User Interface (TUI) provides a real-time analytics dashboard for the Privacy Orchestrator directly in the terminal. It displays PII detection statistics, transformation metrics, and system performance without requiring a web browser.

## Features

- **Real-time Statistics**: View total requests, PII detected, transformations, success rate, and response times
- **PII Detection Breakdown**: Detailed counts for emails, phones, SSNs, credit cards, addresses, and other PII
- **Transformation Metrics**: Track redactions, tokenizations, masking, hashing, encryptions, and bytes processed
- **Performance Monitoring**: CPU usage, memory usage, request rate, error rate, and uptime
- **Interactive Navigation**: Keyboard shortcuts for easy navigation
- **Help System**: Built-in help with keyboard shortcuts
- **Configurable**: Adjustable refresh rate, colors, and mouse support

## Usage

### Starting the TUI

The TUI can be launched from the CLI:

```bash
ai-privacy-proxy tui
```

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `q` | Quit the TUI |
| `Ctrl-C` | Quit the TUI |
| `r` | Refresh data manually |
| `h` | Toggle help screen |
| `Tab` | Navigate to next panel |
| `Shift-Tab` | Navigate to previous panel |

### Layout

The TUI is divided into four main panels:

1. **Statistics Panel** (Left): Overall system statistics
2. **PII Detection Panel** (Center Top): PII detection breakdown
3. **Transformations Panel** (Center Bottom): Transformation metrics
4. **Performance Panel** (Right): System performance metrics

## Configuration

The TUI can be configured via the `TuiConfig` struct:

```rust
pub struct TuiConfig {
    pub refresh_rate_ms: u64,      // Default: 1000ms
    pub enable_colors: bool,        // Default: true
    pub enable_mouse: bool,         // Default: false
    pub max_history_size: usize,    // Default: 1000
}
```

## Architecture

### Module Structure

- `app.rs`: Main TUI application and event loop
- `layout.rs`: Terminal layout management
- `stats.rs`: Statistics display widget
- `detection.rs`: PII detection display widget
- `transformation.rs`: Transformation display widget
- `performance.rs`: Performance display widget
- `realtime.rs`: Real-time data updates
- `navigation.rs`: Keyboard navigation handling
- `config.rs`: TUI configuration
- `error.rs`: TUI-specific error types
- `theme.rs`: Color scheme and styling
- `help.rs`: Help system

### Data Flow

1. `RealtimeUpdater` fetches data from the system (currently mock data)
2. Data is passed to individual widgets (StatsWidget, DetectionWidget, etc.)
3. Widgets render their content in the assigned layout areas
4. The main app handles keyboard events and updates the display

## Testing

Unit tests are provided for key components:

```bash
cargo test --lib tui
```

Test coverage includes:
- Configuration parsing and defaults
- Theme styling
- Navigation key handling
- Real-time data updates

## Future Enhancements

- Connect to actual statistics collection system
- Add historical data visualization
- Implement panel resizing
- Add export functionality
- Support for custom themes
- Integration with system metrics
