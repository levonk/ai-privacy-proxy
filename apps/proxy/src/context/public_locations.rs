use crate::context::types::{ContextResult, ContextType};
use std::collections::HashSet;

/// Default public locations (can be extended via configuration)
const DEFAULT_PUBLIC_LOCATIONS: &[&str] = &[
    // Major cities
    "New York",
    "Los Angeles",
    "Chicago",
    "Houston",
    "Phoenix",
    "Philadelphia",
    "San Antonio",
    "San Diego",
    "Dallas",
    "San Jose",
    "London",
    "Paris",
    "Tokyo",
    "Berlin",
    "Rome",
    "Madrid",
    "Amsterdam",
    "Sydney",
    "Toronto",
    "Vancouver",
    "Singapore",
    "Hong Kong",
    "Dubai",
    "Mumbai",
    "Shanghai",
    "Beijing",
    "Seoul",
    "Moscow",
    "Istanbul",
    // Landmarks
    "Eiffel Tower",
    "Statue of Liberty",
    "Golden Gate Bridge",
    "Empire State Building",
    "Big Ben",
    "Colosseum",
    "Taj Mahal",
    "Great Wall of China",
    "Sydney Opera House",
    "Mount Everest",
    "Grand Canyon",
    "Yellowstone",
    "Yosemite",
    // Public spaces
    "Central Park",
    "Hyde Park",
    "Times Square",
    "Piccadilly Circus",
    "Trafalgar Square",
    "Red Square",
    "Tiananmen Square",
];

/// Public location detector
pub struct PublicLocationDetector {
    /// Set of known public locations
    public_locations: HashSet<String>,
}

impl PublicLocationDetector {
    /// Create a new public location detector with default locations
    pub fn new() -> Self {
        let mut public_locations = HashSet::new();
        for location in DEFAULT_PUBLIC_LOCATIONS {
            public_locations.insert(location.to_lowercase());
        }

        Self { public_locations }
    }

    /// Create a new public location detector with custom locations
    pub fn with_locations(locations: Vec<String>) -> Self {
        let mut public_locations = HashSet::new();
        for location in locations {
            public_locations.insert(location.to_lowercase());
        }

        Self { public_locations }
    }

    /// Add a public location
    pub fn add_location(&mut self, location: String) {
        self.public_locations.insert(location.to_lowercase());
    }

    /// Check if a location is public
    pub fn is_public(&self, location: &str) -> bool {
        self.public_locations.contains(&location.to_lowercase())
    }

    /// Analyze a location and return context result
    pub fn analyze_location(&self, location: &str) -> ContextResult {
        if self.is_public(location) {
            ContextResult::new(
                ContextType::Public,
                0.95,
                format!("Location '{}' is a known public place", location),
            )
        } else {
            ContextResult::new(
                ContextType::Personal,
                0.7,
                format!("Location '{}' is not recognized as public", location),
            )
        }
    }

    /// Get the count of public locations
    pub fn count(&self) -> usize {
        self.public_locations.len()
    }
}

impl Default for PublicLocationDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_public_location_detector_default() {
        let detector = PublicLocationDetector::new();
        assert!(detector.count() > 0);
    }

    #[test]
    fn test_public_location_detector_custom() {
        let detector = PublicLocationDetector::with_locations(vec![
            "Custom City".to_string(),
            "Another Place".to_string(),
        ]);
        assert_eq!(detector.count(), 2);
    }

    #[test]
    fn test_is_public() {
        let detector = PublicLocationDetector::new();
        assert!(detector.is_public("New York"));
        assert!(detector.is_public("new york")); // Case insensitive
        assert!(detector.is_public("Eiffel Tower"));
        assert!(!detector.is_public("Private Home"));
    }

    #[test]
    fn test_add_location() {
        let mut detector = PublicLocationDetector::new();
        let initial_count = detector.count();
        
        detector.add_location("New Public Place".to_string());
        assert_eq!(detector.count(), initial_count + 1);
        assert!(detector.is_public("New Public Place"));
    }

    #[test]
    fn test_analyze_location_public() {
        let detector = PublicLocationDetector::new();
        let result = detector.analyze_location("New York");
        
        assert_eq!(result.context_type, ContextType::Public);
        assert!(result.confidence >= 0.9);
        assert!(result.reason.contains("public place"));
    }

    #[test]
    fn test_analyze_location_private() {
        let detector = PublicLocationDetector::new();
        let result = detector.analyze_location("123 Private Street");
        
        assert_eq!(result.context_type, ContextType::Personal);
        assert!(result.confidence >= 0.5);
        assert!(result.reason.contains("not recognized as public"));
    }
}
