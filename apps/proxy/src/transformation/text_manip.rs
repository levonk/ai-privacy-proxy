/// Text manipulation utilities for applying transformations using byte offsets

/// Replace text at a specific byte range with new text
pub fn replace_at_byte_range(text: &str, start: usize, end: usize, replacement: &str) -> Result<String, String> {
    if start > end {
        return Err(format!("Invalid range: start ({}) > end ({})", start, end));
    }
    
    if end > text.len() {
        return Err(format!("End position {} exceeds text length {}", end, text.len()));
    }
    
    // Ensure the range is at valid UTF-8 boundaries
    if !is_char_boundary(text, start) {
        return Err(format!("Start position {} is not at a valid UTF-8 character boundary", start));
    }
    
    if !is_char_boundary(text, end) {
        return Err(format!("End position {} is not at a valid UTF-8 character boundary", end));
    }
    
    let mut result = String::with_capacity(text.len() - (end - start) + replacement.len());
    result.push_str(&text[..start]);
    result.push_str(replacement);
    result.push_str(&text[end..]);
    
    Ok(result)
}

/// Replace text at multiple byte ranges with corresponding replacements
pub fn replace_at_multiple_ranges(text: &str, replacements: &[(usize, usize, &str)]) -> Result<String, String> {
    if replacements.is_empty() {
        return Ok(text.to_string());
    }
    
    // Sort replacements by start position (descending) to avoid offset issues
    let mut sorted: Vec<(usize, usize, String)> = replacements
        .iter()
        .map(|(start, end, replacement)| (*start, *end, replacement.to_string()))
        .collect();
    sorted.sort_by(|a, b| b.0.cmp(&a.0));
    
    let mut result = text.to_string();
    
    for (start, end, replacement) in sorted {
        result = replace_at_byte_range(&result, start, end, &replacement)?;
    }
    
    Ok(result)
}

/// Adjust byte offsets after a text replacement
pub fn adjust_offsets_after_replacement(
    original_offsets: &[usize],
    replacement_start: usize,
    replacement_end: usize,
    replacement_length: usize,
) -> Vec<usize> {
    let original_length = replacement_end - replacement_start;
    let length_delta = replacement_length as isize - original_length as isize;
    
    original_offsets
        .iter()
        .map(|&offset| {
            if offset < replacement_start {
                offset
            } else if offset >= replacement_end {
                (offset as isize + length_delta) as usize
            } else {
                // Offset is within the replaced range - this is ambiguous
                // We'll move it to the start of the replacement
                replacement_start
            }
        })
        .collect()
}

/// Check if a byte position is at a valid UTF-8 character boundary
pub fn is_char_boundary(text: &str, pos: usize) -> bool {
    if pos == 0 || pos == text.len() {
        return true;
    }
    
    text.as_bytes().get(pos).map(|&byte| {
        // UTF-8 continuation bytes start with 0b10xxxxxx
        (byte & 0xC0) != 0x80
    }).unwrap_or(false)
}

/// Find the nearest valid UTF-8 character boundary at or before the given position
pub fn find_char_boundary_before(text: &str, pos: usize) -> usize {
    let mut pos = pos.min(text.len());
    
    while pos > 0 && !is_char_boundary(text, pos) {
        pos -= 1;
    }
    
    pos
}

/// Find the nearest valid UTF-8 character boundary at or after the given position
pub fn find_char_boundary_after(text: &str, pos: usize) -> usize {
    let mut pos = pos.min(text.len());
    
    while pos < text.len() && !is_char_boundary(text, pos) {
        pos += 1;
    }
    
    pos
}

/// Get the character index from a byte position
pub fn byte_to_char_index(text: &str, byte_pos: usize) -> Result<usize, String> {
    if byte_pos > text.len() {
        return Err(format!("Byte position {} exceeds text length {}", byte_pos, text.len()));
    }
    
    if !is_char_boundary(text, byte_pos) {
        return Err(format!("Byte position {} is not at a valid UTF-8 character boundary", byte_pos));
    }
    
    Ok(text[..byte_pos].chars().count())
}

/// Get the byte position from a character index
pub fn char_to_byte_position(text: &str, char_index: usize) -> Result<usize, String> {
    let mut byte_pos = 0;
    let mut char_count = 0;
    
    for c in text.chars() {
        if char_count == char_index {
            return Ok(byte_pos);
        }
        byte_pos += c.len_utf8();
        char_count += 1;
    }
    
    if char_count == char_index {
        Ok(byte_pos)
    } else {
        Err(format!("Character index {} exceeds text character count {}", char_index, char_count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replace_at_byte_range_basic() {
        let result = replace_at_byte_range("hello world", 6, 11, "universe").unwrap();
        assert_eq!(result, "hello universe");
    }

    #[test]
    fn test_replace_at_byte_range_start() {
        let result = replace_at_byte_range("hello world", 0, 5, "hi").unwrap();
        assert_eq!(result, "hi world");
    }

    #[test]
    fn test_replace_at_byte_range_end() {
        let result = replace_at_byte_range("hello world", 6, 11, "").unwrap();
        assert_eq!(result, "hello ");
    }

    #[test]
    fn test_replace_at_byte_range_invalid_range() {
        let result = replace_at_byte_range("hello", 5, 2, "x");
        assert!(result.is_err());
    }

    #[test]
    fn test_replace_at_byte_range_out_of_bounds() {
        let result = replace_at_byte_range("hello", 0, 10, "x");
        assert!(result.is_err());
    }

    #[test]
    fn test_replace_at_byte_range_utf8() {
        let result = replace_at_byte_range("héllo world", 0, 3, "hi").unwrap();
        // h(1) + é(2) = 3 bytes, so we replace "hél" with "hi"
        assert_eq!(result, "hillo world");
    }

    #[test]
    fn test_replace_at_byte_range_invalid_utf8_boundary() {
        let result = replace_at_byte_range("héllo", 2, 4, "x");
        assert!(result.is_err());
    }

    #[test]
    fn test_replace_at_multiple_ranges() {
        let replacements: Vec<(usize, usize, &str)> = vec![(0, 5, "hi"), (6, 11, "universe")];
        let result = replace_at_multiple_ranges("hello world", &replacements).unwrap();
        assert_eq!(result, "hi universe");
    }

    #[test]
    fn test_replace_at_multiple_ranges_empty() {
        let replacements = vec![];
        let result = replace_at_multiple_ranges("hello world", &replacements).unwrap();
        assert_eq!(result, "hello world");
    }

    #[test]
    fn test_adjust_offsets_after_replacement_expand() {
        let offsets = vec![0, 5, 10, 15];
        let adjusted = adjust_offsets_after_replacement(&offsets, 5, 10, 20);
        assert_eq!(adjusted, vec![0, 5, 25, 30]);
    }

    #[test]
    fn test_adjust_offsets_after_replacement_shrink() {
        let offsets = vec![0, 5, 10, 15];
        let adjusted = adjust_offsets_after_replacement(&offsets, 5, 10, 2);
        assert_eq!(adjusted, vec![0, 5, 7, 12]);
    }

    #[test]
    fn test_adjust_offsets_after_replacement_same_length() {
        let offsets = vec![0, 5, 10, 15];
        let adjusted = adjust_offsets_after_replacement(&offsets, 5, 10, 5);
        assert_eq!(adjusted, vec![0, 5, 10, 15]);
    }

    #[test]
    fn test_is_char_boundary() {
        assert!(is_char_boundary("hello", 0));
        assert!(is_char_boundary("hello", 5));
        assert!(is_char_boundary("hello", 2));
    }

    #[test]
    fn test_is_char_boundary_utf8() {
        let text = "héllo";
        assert!(is_char_boundary(text, 0));
        assert!(is_char_boundary(text, 1)); // 'h'
        assert!(!is_char_boundary(text, 2)); // middle of 'é'
        assert!(is_char_boundary(text, 3)); // after 'é'
    }

    #[test]
    fn test_find_char_boundary_before() {
        let text = "héllo";
        assert_eq!(find_char_boundary_before(text, 2), 1);
        assert_eq!(find_char_boundary_before(text, 3), 3);
    }

    #[test]
    fn test_find_char_boundary_after() {
        let text = "héllo";
        assert_eq!(find_char_boundary_after(text, 2), 3);
        assert_eq!(find_char_boundary_after(text, 3), 3);
    }

    #[test]
    fn test_byte_to_char_index() {
        let result = byte_to_char_index("hello", 2).unwrap();
        assert_eq!(result, 2);
    }

    #[test]
    fn test_byte_to_char_index_utf8() {
        let result = byte_to_char_index("héllo", 3).unwrap();
        assert_eq!(result, 2); // 'h' + 'é' = 2 characters
    }

    #[test]
    fn test_byte_to_char_index_invalid() {
        let result = byte_to_char_index("hello", 10);
        assert!(result.is_err());
    }

    #[test]
    fn test_char_to_byte_position() {
        let result = char_to_byte_position("hello", 2).unwrap();
        assert_eq!(result, 2);
    }

    #[test]
    fn test_char_to_byte_position_utf8() {
        let result = char_to_byte_position("héllo", 2).unwrap();
        assert_eq!(result, 3); // 'h' (1) + 'é' (2) = 3 bytes
    }

    #[test]
    fn test_char_to_byte_position_invalid() {
        let result = char_to_byte_position("hello", 10);
        assert!(result.is_err());
    }
}
