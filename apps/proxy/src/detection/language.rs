use serde::{Deserialize, Serialize};

/// Language support for PII detection
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Language {
    /// English
    English,
    /// Spanish
    Spanish,
    /// French
    French,
    /// German
    German,
    /// Chinese
    Chinese,
    /// Japanese
    Japanese,
    /// Korean
    Korean,
    /// Portuguese
    Portuguese,
    /// Russian
    Russian,
    /// Arabic
    Arabic,
    /// Hindi
    Hindi,
    /// Other
    Other,
}

impl Language {
    /// Get all supported languages
    pub fn all() -> Vec<Language> {
        vec![
            Language::English,
            Language::Spanish,
            Language::French,
            Language::German,
            Language::Chinese,
            Language::Japanese,
            Language::Korean,
            Language::Portuguese,
            Language::Russian,
            Language::Arabic,
            Language::Hindi,
            Language::Other,
        ]
    }

    /// Get the count of supported languages
    pub fn count() -> usize {
        Self::all().len()
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Language> {
        match s.to_lowercase().as_str() {
            "english" | "en" => Some(Language::English),
            "spanish" | "es" => Some(Language::Spanish),
            "french" | "fr" => Some(Language::French),
            "german" | "de" => Some(Language::German),
            "chinese" | "zh" => Some(Language::Chinese),
            "japanese" | "ja" => Some(Language::Japanese),
            "korean" | "ko" => Some(Language::Korean),
            "portuguese" | "pt" => Some(Language::Portuguese),
            "russian" | "ru" => Some(Language::Russian),
            "arabic" | "ar" => Some(Language::Arabic),
            "hindi" | "hi" => Some(Language::Hindi),
            _ => Some(Language::Other),
        }
    }

    /// Get ISO 639-1 language code
    pub fn iso_code(&self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Spanish => "es",
            Language::French => "fr",
            Language::German => "de",
            Language::Chinese => "zh",
            Language::Japanese => "ja",
            Language::Korean => "ko",
            Language::Portuguese => "pt",
            Language::Russian => "ru",
            Language::Arabic => "ar",
            Language::Hindi => "hi",
            Language::Other => "und",
        }
    }

    /// Check if language is supported in MVP
    pub fn is_mvp_supported(&self) -> bool {
        matches!(self, Language::English)
    }
}

/// Language detector (stub for MVP)
pub struct LanguageDetector {
    default_language: Language,
}

impl LanguageDetector {
    /// Create a new language detector
    pub fn new() -> Self {
        Self {
            default_language: Language::English,
        }
    }

    /// Detect language from text (stub implementation)
    /// Note: This is a stub - actual language detection will be implemented
    /// when multi-language support is added
    pub fn detect(&self, _text: &str) -> Language {
        // MVP: Default to English
        self.default_language
    }

    /// Set the default language
    pub fn set_default_language(&mut self, language: Language) {
        self.default_language = language;
    }

    /// Get the default language
    pub fn default_language(&self) -> Language {
        self.default_language
    }
}

impl Default for LanguageDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_count() {
        assert_eq!(Language::count(), 12);
    }

    #[test]
    fn test_language_from_str() {
        assert_eq!(Language::from_str("english"), Some(Language::English));
        assert_eq!(Language::from_str("en"), Some(Language::English));
        assert_eq!(Language::from_str("unknown"), Some(Language::Other));
    }

    #[test]
    fn test_language_iso_code() {
        assert_eq!(Language::English.iso_code(), "en");
        assert_eq!(Language::Spanish.iso_code(), "es");
        assert_eq!(Language::Other.iso_code(), "und");
    }

    #[test]
    fn test_mvp_supported() {
        assert!(Language::English.is_mvp_supported());
        assert!(!Language::Spanish.is_mvp_supported());
    }

    #[test]
    fn test_language_detector() {
        let detector = LanguageDetector::new();
        assert_eq!(detector.detect("hello"), Language::English);
    }

    #[test]
    fn test_set_default_language() {
        let mut detector = LanguageDetector::new();
        detector.set_default_language(Language::Spanish);
        assert_eq!(detector.default_language(), Language::Spanish);
    }
}
