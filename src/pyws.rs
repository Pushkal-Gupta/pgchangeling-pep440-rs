//! Python's whitespace: what `str.strip()` removes and what `\s` matches in a `str`
//! pattern. It differs from Rust's `char::is_whitespace`: Python also counts U+001C to
//! U+001F. The list was taken from Python 3.14 (`[c for c in all chars if c.isspace()]`).

pub(crate) fn is_space(c: char) -> bool {
    matches!(c,
        '\u{9}'..='\u{d}' | '\u{1c}'..='\u{20}' | '\u{85}' | '\u{a0}' | '\u{1680}'
        | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}'
        | '\u{3000}')
}

/// Python's `s.strip()`.
pub(crate) fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// Capital letters Unicode 17.0 added with a small form. Rust's `to_lowercase` (Unicode
/// 17.0 in Rust 1.99) lowers them; Python 3.14's `str.lower()` (Unicode 16.0) leaves them
/// as they are, and to Python they are neither cased nor case-ignorable.
fn is_unicode_17_capital(c: char) -> bool {
    matches!(
        c,
        '\u{a7ce}' | '\u{a7d2}' | '\u{a7d4}' | '\u{16ea0}'..='\u{16eb8}'
    )
}

/// Python 3.14's `s.lower()`.
pub(crate) fn lower(s: &str) -> String {
    if !s.chars().any(is_unicode_17_capital) {
        return s.to_lowercase();
    }
    // Lower the text between those letters on its own: to Python they are not letters,
    // so they also end any context a final sigma looks at.
    let mut out = String::with_capacity(s.len());
    let mut start = 0;
    for (i, c) in s.char_indices() {
        if is_unicode_17_capital(c) {
            out.push_str(&s[start..i].to_lowercase());
            out.push(c);
            start = i + c.len_utf8();
        }
    }
    out.push_str(&s[start..].to_lowercase());
    out
}
