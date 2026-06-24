use crate::tui::theme::TuiTheme;
use ratatui::style::Color;

#[test]
fn test_default_theme() {
    let theme = TuiTheme::default();
    assert_eq!(theme.primary, Color::Blue);
    assert_eq!(theme.secondary, Color::Cyan);
    assert_eq!(theme.success, Color::Green);
    assert_eq!(theme.warning, Color::Yellow);
    assert_eq!(theme.error, Color::Red);
}

#[test]
fn test_theme_styles() {
    let theme = TuiTheme::default();
    let primary_style = theme.primary_style();
    let bold_style = theme.bold_style();
    let dim_style = theme.dim_style();

    assert_eq!(primary_style.fg, Some(theme.primary));
    assert_ne!(bold_style.add_modifier, ratatui::style::Modifier::empty());
    assert_ne!(dim_style.add_modifier, ratatui::style::Modifier::empty());
}
