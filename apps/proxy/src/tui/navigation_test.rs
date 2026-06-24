use crate::tui::navigation::{NavigationAction, NavigationHandler};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[test]
fn test_navigation_quit() {
    let key_event = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
    let action = NavigationHandler::handle_key_event(key_event);
    assert_eq!(action, NavigationAction::Quit);

    let key_event = KeyEvent::new(KeyCode::Char('Q'), KeyModifiers::NONE);
    let action = NavigationHandler::handle_key_event(key_event);
    assert_eq!(action, NavigationAction::Quit);
}

#[test]
fn test_navigation_refresh() {
    let key_event = KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE);
    let action = NavigationHandler::handle_key_event(key_event);
    assert_eq!(action, NavigationAction::Refresh);
}

#[test]
fn test_navigation_help() {
    let key_event = KeyEvent::new(KeyCode::Char('h'), KeyModifiers::NONE);
    let action = NavigationHandler::handle_key_event(key_event);
    assert_eq!(action, NavigationAction::Help);
}

#[test]
fn test_navigation_next_panel() {
    let key_event = KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE);
    let action = NavigationHandler::handle_key_event(key_event);
    assert_eq!(action, NavigationAction::NextPanel);
}

#[test]
fn test_navigation_ctrl_c() {
    let key_event = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    let action = NavigationHandler::handle_key_event(key_event);
    assert_eq!(action, NavigationAction::Quit);
}

#[test]
fn test_navigation_unknown() {
    let key_event = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
    let action = NavigationHandler::handle_key_event(key_event);
    assert_eq!(action, NavigationAction::Unknown);
}
