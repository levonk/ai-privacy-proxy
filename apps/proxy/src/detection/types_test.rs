#[cfg(test)]
mod tests {
    use crate::detection::types::PIIType;

    #[test]
    fn test_all_pii_types() {
        let types = PIIType::all();
        assert_eq!(types.len(), 22);
    }

    #[test]
    fn test_pii_type_count() {
        assert_eq!(PIIType::count(), 22);
    }

    #[test]
    fn test_pii_type_display() {
        assert_eq!(PIIType::Email.to_string(), "EMAIL");
        assert_eq!(PIIType::SSN.to_string(), "SSN");
        assert_eq!(PIIType::PersonName.to_string(), "PERSON_NAME");
    }

    #[test]
    fn test_pii_type_from_str() {
        assert_eq!(PIIType::from_str("EMAIL"), Some(PIIType::Email));
        assert_eq!(PIIType::from_str("email"), Some(PIIType::Email));
        assert_eq!(PIIType::from_str("SSN"), Some(PIIType::SSN));
        assert_eq!(PIIType::from_str("INVALID"), None);
    }

    #[test]
    fn test_pii_type_serialization() {
        let pii_type = PIIType::Email;
        let serialized = serde_json::to_string(&pii_type).unwrap();
        assert_eq!(serialized, "\"EMAIL\"");
        
        let deserialized: PIIType = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized, PIIType::Email);
    }

    #[test]
    fn test_pii_type_roundtrip() {
        let original = PIIType::CreditCard;
        let serialized = serde_json::to_string(&original).unwrap();
        let deserialized: PIIType = serde_json::from_str(&serialized).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_all_pii_types_unique() {
        let types = PIIType::all();
        let unique_types: std::collections::HashSet<_> = types.iter().collect();
        assert_eq!(types.len(), unique_types.len());
    }
}
