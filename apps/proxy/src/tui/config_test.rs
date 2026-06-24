use crate::tui::config::TuiConfig;

#[test]
fn test_default_config() {
    let config = TuiConfig::default();
    assert_eq!(config.refresh_rate_ms, 1000);
    assert_eq!(config.enable_colors, true);
    assert_eq!(config.enable_mouse, false);
    assert_eq!(config.max_history_size, 1000);
}

#[test]
fn test_config_custom() {
    let config = TuiConfig {
        refresh_rate_ms: 500,
        enable_colors: false,
        enable_mouse: true,
        max_history_size: 500,
    };
    assert_eq!(config.refresh_rate_ms, 500);
    assert_eq!(config.enable_colors, false);
    assert_eq!(config.enable_mouse, true);
    assert_eq!(config.max_history_size, 500);
}
