use crate::tui::realtime::{RealtimeData, RealtimeUpdater};
use std::time::Duration;

#[test]
fn test_realtime_data_default() {
    let data = RealtimeData::default();
    assert_eq!(data.stats.total_requests, 0);
    assert_eq!(data.detection.email_count, 0);
    assert_eq!(data.transformation.redaction_count, 0);
    assert_eq!(data.performance.cpu_usage_percent, 0.0);
}

#[test]
fn test_realtime_updater_new() {
    let updater = RealtimeUpdater::new();
    let data = updater.get_data();
    assert_eq!(data.stats.total_requests, 0);
}

#[test]
fn test_realtime_updater_should_update() {
    let updater = RealtimeUpdater::new();
    assert!(updater.should_update(Duration::from_millis(0)));
    assert!(!updater.should_update(Duration::from_secs(100)));
}

#[test]
fn test_realtime_updater_update() {
    let mut updater = RealtimeUpdater::new();
    let new_data = RealtimeData::default();
    updater.update(new_data.clone());
    assert_eq!(updater.get_data().stats.total_requests, 0);
}

#[test]
fn test_realtime_updater_fetch_mock_data() {
    let mut updater = RealtimeUpdater::new();
    updater.fetch_mock_data();
    let data = updater.get_data();
    assert_eq!(data.stats.total_requests, 1000);
    assert_eq!(data.detection.email_count, 100);
    assert_eq!(data.transformation.redaction_count, 80);
    assert_eq!(data.performance.cpu_usage_percent, 25.5);
}
