/// Byte-level offset calculation utilities
pub struct OffsetCalculator;

impl OffsetCalculator {
    /// Calculate byte offset from character position
    pub fn char_to_byte_offset(text: &str, char_offset: usize) -> Option<usize> {
        if char_offset > text.chars().count() {
            return None;
        }
        
        text.char_indices()
            .nth(char_offset)
            .map(|(byte_offset, _)| byte_offset)
    }

    /// Calculate character position from byte offset
    pub fn byte_to_char_offset(text: &str, byte_offset: usize) -> Option<usize> {
        if byte_offset > text.len() {
            return None;
        }
        
        Some(text[..byte_offset].chars().count())
    }

    /// Validate byte offsets are within text bounds
    pub fn validate_offsets(text: &str, start: usize, end: usize) -> bool {
        if start > end {
            return false;
        }
        
        if end > text.len() {
            return false;
        }
        
        true
    }

    /// Get the text slice for given byte offsets
    pub fn get_slice(text: &str, start: usize, end: usize) -> Option<&str> {
        if !Self::validate_offsets(text, start, end) {
            return None;
        }
        
        Some(&text[start..end])
    }

    /// Calculate byte length of a character
    pub fn char_byte_length(c: char) -> usize {
        c.len_utf8()
    }

    /// Calculate total byte length of a string
    pub fn string_byte_length(s: &str) -> usize {
        s.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_char_to_byte_offset() {
        let text = "hello world";
        assert_eq!(OffsetCalculator::char_to_byte_offset(text, 0), Some(0));
        assert_eq!(OffsetCalculator::char_to_byte_offset(text, 5), Some(5));
        assert_eq!(OffsetCalculator::char_to_byte_offset(text, 10), Some(10)); // Last valid character
        assert_eq!(OffsetCalculator::char_to_byte_offset(text, 11), None); // Out of bounds
        assert_eq!(OffsetCalculator::char_to_byte_offset(text, 12), None);
    }

    #[test]
    fn test_char_to_byte_offset_unicode() {
        let text = "héllo wörld";
        assert_eq!(OffsetCalculator::char_to_byte_offset(text, 0), Some(0));
        assert_eq!(OffsetCalculator::char_to_byte_offset(text, 1), Some(1));
        assert_eq!(OffsetCalculator::char_to_byte_offset(text, 2), Some(3)); // 'é' is 2 bytes
    }

    #[test]
    fn test_byte_to_char_offset() {
        let text = "hello world";
        assert_eq!(OffsetCalculator::byte_to_char_offset(text, 0), Some(0));
        assert_eq!(OffsetCalculator::byte_to_char_offset(text, 5), Some(5));
        assert_eq!(OffsetCalculator::byte_to_char_offset(text, 11), Some(11));
        assert_eq!(OffsetCalculator::byte_to_char_offset(text, 12), None);
    }

    #[test]
    fn test_validate_offsets() {
        let text = "hello world";
        assert!(OffsetCalculator::validate_offsets(text, 0, 5));
        assert!(OffsetCalculator::validate_offsets(text, 5, 11));
        assert!(!OffsetCalculator::validate_offsets(text, 5, 4)); // start > end
        assert!(!OffsetCalculator::validate_offsets(text, 0, 12)); // end > len
    }

    #[test]
    fn test_get_slice() {
        let text = "hello world";
        assert_eq!(OffsetCalculator::get_slice(text, 0, 5), Some("hello"));
        assert_eq!(OffsetCalculator::get_slice(text, 6, 11), Some("world"));
        assert_eq!(OffsetCalculator::get_slice(text, 0, 12), None);
    }

    #[test]
    fn test_char_byte_length() {
        assert_eq!(OffsetCalculator::char_byte_length('a'), 1);
        assert_eq!(OffsetCalculator::char_byte_length('é'), 2);
        assert_eq!(OffsetCalculator::char_byte_length('世'), 3);
    }

    #[test]
    fn test_string_byte_length() {
        assert_eq!(OffsetCalculator::string_byte_length("hello"), 5);
        assert_eq!(OffsetCalculator::string_byte_length("héllo"), 6);
        assert_eq!(OffsetCalculator::string_byte_length("世界"), 6);
    }
}
