use serde::{Deserialize, Serialize};
use std::fmt;

/// PII type categories supported by the detection engine
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PIIType {
    /// Person's full name or individual name components
    PersonName,
    /// Email address
    Email,
    /// Phone number
    Phone,
    /// Social Security Number (US)
    SSN,
    /// Physical address
    Address,
    /// Date of birth or other dates
    Date,
    /// Geographic location
    Location,
    /// Health information
    HealthInfo,
    /// API key or secret
    APIKey,
    /// Credit card number
    CreditCard,
    /// Bank account number
    BankAccount,
    /// Passport number
    Passport,
    /// Driver's license number
    DriversLicense,
    /// Tax ID
    TaxID,
    /// IP address
    IPAddress,
    /// MAC address
    MACAddress,
    /// URL
    URL,
    /// Username
    Username,
    /// Password
    Password,
    /// Token
    Token,
    /// Certificate
    Certificate,
    /// Other sensitive information
    Other,
}

impl fmt::Display for PIIType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PIIType::PersonName => write!(f, "PERSON_NAME"),
            PIIType::Email => write!(f, "EMAIL"),
            PIIType::Phone => write!(f, "PHONE"),
            PIIType::SSN => write!(f, "SSN"),
            PIIType::Address => write!(f, "ADDRESS"),
            PIIType::Date => write!(f, "DATE"),
            PIIType::Location => write!(f, "LOCATION"),
            PIIType::HealthInfo => write!(f, "HEALTH_INFO"),
            PIIType::APIKey => write!(f, "API_KEY"),
            PIIType::CreditCard => write!(f, "CREDIT_CARD"),
            PIIType::BankAccount => write!(f, "BANK_ACCOUNT"),
            PIIType::Passport => write!(f, "PASSPORT"),
            PIIType::DriversLicense => write!(f, "DRIVERS_LICENSE"),
            PIIType::TaxID => write!(f, "TAX_ID"),
            PIIType::IPAddress => write!(f, "IP_ADDRESS"),
            PIIType::MACAddress => write!(f, "MAC_ADDRESS"),
            PIIType::URL => write!(f, "URL"),
            PIIType::Username => write!(f, "USERNAME"),
            PIIType::Password => write!(f, "PASSWORD"),
            PIIType::Token => write!(f, "TOKEN"),
            PIIType::Certificate => write!(f, "CERTIFICATE"),
            PIIType::Other => write!(f, "OTHER"),
        }
    }
}

impl PIIType {
    /// Get all PII types
    pub fn all() -> Vec<PIIType> {
        vec![
            PIIType::PersonName,
            PIIType::Email,
            PIIType::Phone,
            PIIType::SSN,
            PIIType::Address,
            PIIType::Date,
            PIIType::Location,
            PIIType::HealthInfo,
            PIIType::APIKey,
            PIIType::CreditCard,
            PIIType::BankAccount,
            PIIType::Passport,
            PIIType::DriversLicense,
            PIIType::TaxID,
            PIIType::IPAddress,
            PIIType::MACAddress,
            PIIType::URL,
            PIIType::Username,
            PIIType::Password,
            PIIType::Token,
            PIIType::Certificate,
            PIIType::Other,
        ]
    }

    /// Get the count of PII types
    pub fn count() -> usize {
        Self::all().len()
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<PIIType> {
        match s.to_uppercase().as_str() {
            "PERSON_NAME" => Some(PIIType::PersonName),
            "EMAIL" => Some(PIIType::Email),
            "PHONE" => Some(PIIType::Phone),
            "SSN" => Some(PIIType::SSN),
            "ADDRESS" => Some(PIIType::Address),
            "DATE" => Some(PIIType::Date),
            "LOCATION" => Some(PIIType::Location),
            "HEALTH_INFO" => Some(PIIType::HealthInfo),
            "API_KEY" => Some(PIIType::APIKey),
            "CREDIT_CARD" => Some(PIIType::CreditCard),
            "BANK_ACCOUNT" => Some(PIIType::BankAccount),
            "PASSPORT" => Some(PIIType::Passport),
            "DRIVERS_LICENSE" => Some(PIIType::DriversLicense),
            "TAX_ID" => Some(PIIType::TaxID),
            "IP_ADDRESS" => Some(PIIType::IPAddress),
            "MAC_ADDRESS" => Some(PIIType::MACAddress),
            "URL" => Some(PIIType::URL),
            "USERNAME" => Some(PIIType::Username),
            "PASSWORD" => Some(PIIType::Password),
            "TOKEN" => Some(PIIType::Token),
            "CERTIFICATE" => Some(PIIType::Certificate),
            "OTHER" => Some(PIIType::Other),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pii_type_count() {
        assert_eq!(PIIType::count(), 22);
    }

    #[test]
    fn test_pii_type_display() {
        assert_eq!(PIIType::Email.to_string(), "EMAIL");
        assert_eq!(PIIType::SSN.to_string(), "SSN");
    }

    #[test]
    fn test_pii_type_from_str() {
        assert_eq!(PIIType::from_str("EMAIL"), Some(PIIType::Email));
        assert_eq!(PIIType::from_str("email"), Some(PIIType::Email));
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
}
