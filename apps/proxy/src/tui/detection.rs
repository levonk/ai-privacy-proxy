use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

#[derive(Debug, Clone, Default)]
pub struct DetectionData {
    pub email_count: u64,
    pub phone_count: u64,
    pub ssn_count: u64,
    pub credit_card_count: u64,
    pub address_count: u64,
    pub other_pii_count: u64,
}

pub struct DetectionWidget {
    data: DetectionData,
}

impl DetectionWidget {
    pub fn new(data: DetectionData) -> Self {
        Self { data }
    }

    pub fn update(&mut self, data: DetectionData) {
        self.data = data;
    }

    pub fn render(&self, frame: &mut Frame, area: ratatui::layout::Rect) {
        let block = Block::default()
            .title("PII Detection")
            .borders(Borders::ALL);

        let content = format!(
            "Emails: {}\n\
             Phones: {}\n\
             SSNs: {}\n\
             Credit Cards: {}\n\
             Addresses: {}\n\
             Other PII: {}",
            self.data.email_count,
            self.data.phone_count,
            self.data.ssn_count,
            self.data.credit_card_count,
            self.data.address_count,
            self.data.other_pii_count
        );

        let paragraph = Paragraph::new(content)
            .block(block)
            .wrap(Wrap { trim: true });

        frame.render_widget(paragraph, area);
    }
}
