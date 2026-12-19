use super::ParseError;

/// Trims surrounding whitespace, then refuses empty, oversized or control character input.
pub(super) fn clean(input: &str, max: usize) -> Result<&str, ParseError> {
    let s = input.trim();
    if s.is_empty() {
        return Err(ParseError::Empty);
    }
    if s.len() > max {
        return Err(ParseError::TooLong { max });
    }
    if s.chars().any(char::is_control) {
        return Err(ParseError::ControlCharacter);
    }
    Ok(s)
}
