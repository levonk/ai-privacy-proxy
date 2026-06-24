use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

#[derive(Debug, Clone, Default)]
pub struct StatsData {
    pub total_requests: u64,
    pub total_pii_detected: u64,
    pub total_transformations: u64,
    pub success_rate: f64,
    pub avg_response_time_ms: f64,
}

pub struct StatsWidget {
    data: StatsData,
}

impl StatsWidget {
    pub fn new(data: StatsData) -> Self {
        Self { data }
    }

    pub fn update(&mut self, data: StatsData) {
        self.data = data;
    }

    pub fn render(&self, frame: &mut Frame, area: ratatui::layout::Rect) {
        let block = Block::default()
            .title("Statistics")
            .borders(Borders::ALL);

        let content = format!(
            "Total Requests: {}\n\
             PII Detected: {}\n\
             Transformations: {}\n\
             Success Rate: {:.1}%\n\
             Avg Response: {:.1}ms",
            self.data.total_requests,
            self.data.total_pii_detected,
            self.data.total_transformations,
            self.data.success_rate,
            self.data.avg_response_time_ms
        );

        let paragraph = Paragraph::new(content)
            .block(block)
            .wrap(Wrap { trim: true });

        frame.render_widget(paragraph, area);
    }
}
