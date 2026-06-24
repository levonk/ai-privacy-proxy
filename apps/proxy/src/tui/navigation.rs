use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationAction {
    Quit,
    Refresh,
    NextPanel,
    PreviousPanel,
    Help,
    Unknown,
}

pub struct NavigationHandler;

impl NavigationHandler {
    pub fn handle_key_event(key_event: KeyEvent) -> NavigationAction {
        match key_event.code {
            KeyCode::Char('q') | KeyCode::Char('Q') => NavigationAction::Quit,
            KeyCode::Char('r') | KeyCode::Char('R') => NavigationAction::Refresh,
            KeyCode::Char('h') | KeyCode::Char('H') => NavigationAction::Help,
            KeyCode::Tab => NavigationAction::NextPanel,
            KeyCode::BackTab => NavigationAction::PreviousPanel,
            KeyCode::Char('c') if key_event.modifiers.contains(KeyModifiers::CONTROL) => {
                NavigationAction::Quit
            }
            _ => NavigationAction::Unknown,
        }
    }
}
