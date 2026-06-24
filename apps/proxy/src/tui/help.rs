use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

pub struct HelpWidget;

impl HelpWidget {
    pub fn render(frame: &mut Frame, area: ratatui::layout::Rect) {
        let block = Block::default()
            .title("Help")
            .borders(Borders::ALL);

        let content = "Keyboard Shortcuts:\n\
                       q / Ctrl-C - Quit\n\
                       r - Refresh data\n\
                       h - Toggle help\n\
                       Tab - Next panel\n\
                       Shift-Tab - Previous panel";

        let paragraph = Paragraph::new(content)
            .block(block)
            .wrap(Wrap { trim: true });

        frame.render_widget(paragraph, area);
    }
}
