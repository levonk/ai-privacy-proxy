use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

#[derive(Debug, Clone, Default)]
pub struct TransformationData {
    pub redaction_count: u64,
    pub tokenization_count: u64,
    pub masking_count: u64,
    pub hashing_count: u64,
    pub encryption_count: u64,
    pub total_bytes_processed: u64,
}

pub struct TransformationWidget {
    data: TransformationData,
}

impl TransformationWidget {
    pub fn new(data: TransformationData) -> Self {
        Self { data }
    }

    pub fn update(&mut self, data: TransformationData) {
        self.data = data;
    }

    pub fn render(&self, frame: &mut Frame, area: ratatui::layout::Rect) {
        let block = Block::default()
            .title("Transformations")
            .borders(Borders::ALL);

        let content = format!(
            "Redactions: {}\n\
             Tokenizations: {}\n\
             Masking: {}\n\
             Hashing: {}\n\
             Encryptions: {}\n\
             Bytes Processed: {}",
            self.data.redaction_count,
            self.data.tokenization_count,
            self.data.masking_count,
            self.data.hashing_count,
            self.data.encryption_count,
            self.data.total_bytes_processed
        );

        let paragraph = Paragraph::new(content)
            .block(block)
            .wrap(Wrap { trim: true });

        frame.render_widget(paragraph, area);
    }
}
