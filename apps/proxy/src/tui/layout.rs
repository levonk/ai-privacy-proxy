use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};

#[derive(Debug, Clone, Copy)]
pub struct TuiLayout {
    pub main: Rect,
    pub header: Rect,
    pub stats: Rect,
    pub detection: Rect,
    pub transformation: Rect,
    pub performance: Rect,
    pub footer: Rect,
}

impl TuiLayout {
    pub fn new(area: Rect) -> Self {
        // Vertical layout: header, main content, footer
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),  // Header
                Constraint::Min(0),    // Main content
                Constraint::Length(2), // Footer
            ])
            .split(area);

        let header = chunks[0];
        let main = chunks[1];
        let footer = chunks[2];

        // Horizontal layout for main content
        let main_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(30), // Left panel (stats)
                Constraint::Percentage(40), // Center panel (detection/transformation)
                Constraint::Percentage(30), // Right panel (performance)
            ])
            .split(main);

        let stats = main_chunks[0];
        let center = main_chunks[1];
        let performance = main_chunks[2];

        // Vertical layout for center panel
        let center_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(50), // Detection
                Constraint::Percentage(50), // Transformation
            ])
            .split(center);

        let detection = center_chunks[0];
        let transformation = center_chunks[1];

        Self {
            main,
            header,
            stats,
            detection,
            transformation,
            performance,
            footer,
        }
    }
}
