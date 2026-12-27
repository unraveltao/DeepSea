//! Display-filter input helpers: field-name completion token and history
//! navigation. Pure functions so they can be unit tested without a window.

/// Characters that make up a protocol/field name token in a display filter.
fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '.'
}

/// Return the trailing field-name token of the filter text when it is worth
/// completing: the token must end at the end of the text and contain at least
/// one ASCII letter (bare numbers and punctuation are never completed).
pub fn completion_query(text: &str) -> Option<&str> {
    let start = text
        .char_indices()
        .rev()
        .take_while(|(_, c)| is_token_char(*c))
        .last()
        .map(|(i, _)| i)
        .unwrap_or(text.len());
    let token = &text[start..];
    if token.is_empty() || !token.chars().any(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some(token)
}

/// Replace the trailing field-name token with the accepted completion and
/// append a trailing space so the next term can be typed immediately.
pub fn accept_completion(text: &str, completion: &str) -> String {
    let start = text
        .char_indices()
        .rev()
        .take_while(|(_, c)| is_token_char(*c))
        .last()
        .map(|(i, _)| i)
        .unwrap_or(text.len());
    format!("{}{completion} ", &text[..start])
}

/// Pick the next history entry for Up (-1) / Down (1) navigation. Returns the
/// new index, where `None` means "back to the live draft". `draft` is the text
/// typed before navigation started; it is restored when stepping past the
/// newest entry.
pub fn history_step(current: Option<usize>, len: usize, delta: i64) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match (current, delta) {
        (None, d) if d < 0 => Some(0),
        (None, _) => None,
        (Some(i), d) if d < 0 => Some((i + 1).min(len - 1)),
        (Some(i), _) => {
            if i == 0 {
                None
            } else {
                Some(i - 1)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_query_takes_trailing_field_token() {
        assert_eq!(completion_query("dns"), Some("dns"));
        assert_eq!(completion_query("tcp.port == 4"), None, "numbers are not completed");
        assert_eq!(completion_query("tcp.port == "), None);
        assert_eq!(completion_query("dns and tc"), Some("tc"));
        assert_eq!(completion_query("!dns"), Some("dns"));
        assert_eq!(completion_query("http.request.uri"), Some("http.request.uri"));
        assert_eq!(completion_query(""), None);
        assert_eq!(completion_query("   "), None);
        assert_eq!(completion_query("frame.len > 100 and dns"), Some("dns"));
    }

    #[test]
    fn accept_completion_replaces_only_the_trailing_token() {
        assert_eq!(accept_completion("dns", "dns.flags"), "dns.flags ");
        assert_eq!(accept_completion("dns and tc", "tcp.port"), "dns and tcp.port ");
        assert_eq!(accept_completion("", "dns"), "dns ");
        assert_eq!(accept_completion("!dn", "dns"), "!dns ");
        assert_eq!(
            accept_completion("tcp.port == 443 and ht", "http"),
            "tcp.port == 443 and http "
        );
    }

    #[test]
    fn history_step_walks_recent_entries_and_returns_to_draft() {
        assert_eq!(history_step(None, 0, -1), None);
        assert_eq!(history_step(None, 3, 1), None);
        assert_eq!(history_step(None, 3, -1), Some(0));
        assert_eq!(history_step(Some(0), 3, -1), Some(1));
        assert_eq!(history_step(Some(2), 3, -1), Some(2), "clamps at oldest");
        assert_eq!(history_step(Some(2), 3, 1), Some(1));
        assert_eq!(history_step(Some(0), 3, 1), None, "down past newest returns to draft");
    }
}
