use crate::Invalid;

/// Trims `text` and checks that it has 1 to `max` characters and no control characters.
pub(crate) fn checked(
    text: &str,
    max: usize,
    length: Invalid,
    character: Invalid,
) -> Result<String, Invalid> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > max {
        return Err(length);
    }
    // Names and texts are shown on one line.
    if text.chars().any(char::is_control) {
        return Err(character);
    }
    Ok(text.to_string())
}
