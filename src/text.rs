//! Byte offsets, not grapheme or UTF-16 indices.
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextError {
    InvalidRange,
}

/// Reject reversed, out-of-bounds and non-scalar-boundary ranges.
pub fn slice(text: &str, range: Range<usize>) -> Result<&str, TextError> {
    text.get(range).ok_or(TextError::InvalidRange)
}

/// Return whether content changed. Invalid ranges leave the input untouched.
pub fn replace(text: &mut String, range: Range<usize>, replacement: &str) -> Result<bool, TextError> {
    if slice(text, range.clone())? == replacement {
        return Ok(false);
    }
    text.replace_range(range, replacement);
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multilingual_ranges() {
        let s = "Aế漢日👩";
        assert_eq!(slice(s, 1..4), Ok("ế"));
        assert_eq!(slice(s, 4..10), Ok("漢日"));
        assert_eq!(slice(s, 10..14), Ok("👩"));
    }

    #[test]
    fn invalid_ranges_preserve_bytes() {
        let mut s = String::from("ế👩");
        for range in [1..3, 0..2, 3..4, 7..8, 5..2, usize::MAX..usize::MAX] {
            assert_eq!(replace(&mut s, range, "x"), Err(TextError::InvalidRange));
            assert_eq!(s, "ế👩");
        }
    }

    #[test]
    fn insert_delete_and_noop() {
        let mut s = String::new();
        assert_eq!(replace(&mut s, 0..0, "漢"), Ok(true));
        assert_eq!(replace(&mut s, 3..3, "ế"), Ok(true));
        assert_eq!(replace(&mut s, 0..3, "漢"), Ok(false));
        assert_eq!(replace(&mut s, 0..3, ""), Ok(true));
        assert_eq!(s, "ế");
    }

    #[test]
    fn preserve_normalization_and_line_endings() {
        let mut s = String::from("é\r\n👩‍💻");
        assert_eq!(replace(&mut s, 0..2, "e\u{301}"), Ok(true));
        assert_eq!(s.as_bytes(), "e\u{301}\r\n👩‍💻".as_bytes());
    }

    #[test]
    fn scalar_boundary_is_not_grapheme_boundary() {
        let mut s = String::from("e\u{301}");
        assert_eq!(replace(&mut s, 1..3, ""), Ok(true));
        assert_eq!(s, "e");
    }

    #[test]
    fn all_byte_pairs_match_scalar_boundary_oracle() {
        let s = "Aếe\u{301}漢👩‍💻\r\n";
        for start in 0..=s.len()+1 {
            for end in 0..=s.len()+1 {
                let valid = start <= end && end <= s.len()
                    && s.is_char_boundary(start) && s.is_char_boundary(end);
                assert_eq!(slice(s, start..end).is_ok(), valid);
            }
        }
    }
}
