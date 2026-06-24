use toon_format::{Delimiter, Indent};

/// Configuration for TOON output formatting
#[derive(Debug, Clone)]
pub struct ToonConfig {
    /// Delimiter to use in TOON output
    pub delimiter: Delimiter,
    /// Indentation style
    pub indent: Indent,
    /// Enable key folding for token optimization
    pub key_folding_enabled: bool,
    /// Maximum depth for key folding
    pub flatten_depth: usize,
}

impl Default for ToonConfig {
    fn default() -> Self {
        Self {
            delimiter: Delimiter::Comma,
            indent: Indent::Spaces(2),
            key_folding_enabled: false,
            flatten_depth: usize::MAX,
        }
    }
}

impl ToonConfig {
    /// Create a new TOON configuration with default settings
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the delimiter
    pub fn with_delimiter(mut self, delimiter: Delimiter) -> Self {
        self.delimiter = delimiter;
        self
    }

    /// Set the indentation
    pub fn with_indent(mut self, indent: Indent) -> Self {
        self.indent = indent;
        self
    }

    /// Enable key folding
    pub fn with_key_folding(mut self, enabled: bool) -> Self {
        self.key_folding_enabled = enabled;
        self
    }

    /// Set the flatten depth for key folding
    pub fn with_flatten_depth(mut self, depth: usize) -> Self {
        self.flatten_depth = depth;
        self
    }

    /// Create a compact configuration (no indentation)
    pub fn compact() -> Self {
        Self {
            delimiter: Delimiter::Comma,
            indent: Indent::Spaces(0),
            key_folding_enabled: true,
            flatten_depth: usize::MAX,
        }
    }

    /// Create a pretty configuration (4-space indentation)
    pub fn pretty() -> Self {
        Self {
            delimiter: Delimiter::Comma,
            indent: Indent::Spaces(4),
            key_folding_enabled: false,
            flatten_depth: usize::MAX,
        }
    }

    /// Create a tab-delimited configuration
    pub fn tab_delimited() -> Self {
        Self {
            delimiter: Delimiter::Tab,
            indent: Indent::Spaces(2),
            key_folding_enabled: false,
            flatten_depth: usize::MAX,
        }
    }

    /// Create a pipe-delimited configuration
    pub fn pipe_delimited() -> Self {
        Self {
            delimiter: Delimiter::Pipe,
            indent: Indent::Spaces(2),
            key_folding_enabled: false,
            flatten_depth: usize::MAX,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = ToonConfig::default();
        assert_eq!(config.delimiter, Delimiter::Comma);
        assert_eq!(config.indent, Indent::Spaces(2));
        assert!(!config.key_folding_enabled);
    }

    #[test]
    fn test_compact_config() {
        let config = ToonConfig::compact();
        assert_eq!(config.indent, Indent::Spaces(0));
        assert!(config.key_folding_enabled);
    }

    #[test]
    fn test_pretty_config() {
        let config = ToonConfig::pretty();
        assert_eq!(config.indent, Indent::Spaces(4));
        assert!(!config.key_folding_enabled);
    }

    #[test]
    fn test_tab_delimited_config() {
        let config = ToonConfig::tab_delimited();
        assert_eq!(config.delimiter, Delimiter::Tab);
    }

    #[test]
    fn test_pipe_delimited_config() {
        let config = ToonConfig::pipe_delimited();
        assert_eq!(config.delimiter, Delimiter::Pipe);
    }

    #[test]
    fn test_builder_pattern() {
        let config = ToonConfig::new()
            .with_delimiter(Delimiter::Tab)
            .with_indent(Indent::Spaces(4))
            .with_key_folding(true)
            .with_flatten_depth(5);

        assert_eq!(config.delimiter, Delimiter::Tab);
        assert_eq!(config.indent, Indent::Spaces(4));
        assert!(config.key_folding_enabled);
        assert_eq!(config.flatten_depth, 5);
    }
}
