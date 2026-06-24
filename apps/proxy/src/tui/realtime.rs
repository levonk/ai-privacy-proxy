use crate::tui::detection::DetectionData;
use crate::tui::performance::PerformanceData;
use crate::tui::stats::StatsData;
use crate::tui::transformation::TransformationData;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct RealtimeData {
    pub stats: StatsData,
    pub detection: DetectionData,
    pub transformation: TransformationData,
    pub performance: PerformanceData,
}

impl Default for RealtimeData {
    fn default() -> Self {
        Self {
            stats: StatsData::default(),
            detection: DetectionData::default(),
            transformation: TransformationData::default(),
            performance: PerformanceData::default(),
        }
    }
}

pub struct RealtimeUpdater {
    data: RealtimeData,
    last_update: std::time::Instant,
}

impl RealtimeUpdater {
    pub fn new() -> Self {
        Self {
            data: RealtimeData::default(),
            last_update: std::time::Instant::now(),
        }
    }

    pub fn get_data(&self) -> &RealtimeData {
        &self.data
    }

    pub fn should_update(&self, interval: Duration) -> bool {
        self.last_update.elapsed() >= interval
    }

    pub fn update(&mut self, data: RealtimeData) {
        self.data = data;
        self.last_update = std::time::Instant::now();
    }

    // Placeholder for actual data fetching from the system
    // This would connect to the actual statistics collection system
    pub fn fetch_mock_data(&mut self) {
        self.data = RealtimeData {
            stats: StatsData {
                total_requests: 1000,
                total_pii_detected: 250,
                total_transformations: 200,
                success_rate: 98.5,
                avg_response_time_ms: 45.2,
            },
            detection: DetectionData {
                email_count: 100,
                phone_count: 50,
                ssn_count: 30,
                credit_card_count: 40,
                address_count: 20,
                other_pii_count: 10,
            },
            transformation: TransformationData {
                redaction_count: 80,
                tokenization_count: 60,
                masking_count: 30,
                hashing_count: 20,
                encryption_count: 10,
                total_bytes_processed: 1024000,
            },
            performance: PerformanceData {
                cpu_usage_percent: 25.5,
                memory_usage_mb: 512,
                memory_percent: 12.5,
                request_rate_per_sec: 45.2,
                error_rate_percent: 0.5,
                uptime_seconds: 3600,
            },
        };
    }
}
