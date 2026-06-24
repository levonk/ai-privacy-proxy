use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

#[derive(Debug, Clone, Default)]
pub struct PerformanceData {
    pub cpu_usage_percent: f64,
    pub memory_usage_mb: u64,
    pub memory_percent: f64,
    pub request_rate_per_sec: f64,
    pub error_rate_percent: f64,
    pub uptime_seconds: u64,
}

pub struct PerformanceWidget {
    data: PerformanceData,
}

impl PerformanceWidget {
    pub fn new(data: PerformanceData) -> Self {
        Self { data }
    }

    pub fn update(&mut self, data: PerformanceData) {
        self.data = data;
    }

    pub fn render(&self, frame: &mut Frame, area: ratatui::layout::Rect) {
        let block = Block::default()
            .title("Performance")
            .borders(Borders::ALL);

        let content = format!(
            "CPU: {:.1}%\n\
             Memory: {}MB ({:.1}%)\n\
             Rate: {:.1}/s\n\
             Errors: {:.1}%\n\
             Uptime: {}s",
            self.data.cpu_usage_percent,
            self.data.memory_usage_mb,
            self.data.memory_percent,
            self.data.request_rate_per_sec,
            self.data.error_rate_percent,
            self.data.uptime_seconds
        );

        let paragraph = Paragraph::new(content)
            .block(block)
            .wrap(Wrap { trim: true });

        frame.render_widget(paragraph, area);
    }
}
