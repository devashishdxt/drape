use std::borrow::Cow;

use crate::TabPolicy;

pub(crate) fn normalize_tabs_if_needed(input: &str, policy: TabPolicy) -> Cow<'_, str> {
    match policy {
        TabPolicy::Preserve => Cow::Borrowed(input),
        TabPolicy::Expand { width } => normalize_tabs(input, width),
    }
}

fn normalize_tabs(input: &str, width: usize) -> Cow<'_, str> {
    if width == 0 || !input.contains('\t') {
        return Cow::Borrowed(input);
    }

    let mut out = String::with_capacity(input.len());
    let mut col = 0usize;

    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' => copy_escape_sequence(ch, &mut chars, &mut out),
            '\t' => {
                let spaces = width - (col % width);
                out.extend(std::iter::repeat_n(' ', spaces));
                col += spaces;
            }
            '\n' => {
                out.push(ch);
                col = 0;
            }
            '\r' => out.push(ch),
            _ => {
                out.push(ch);
                let mut buffer = [0; 4];
                col += textwrap::core::display_width(ch.encode_utf8(&mut buffer));
            }
        }
    }

    Cow::Owned(out)
}

fn copy_escape_sequence(
    escape: char,
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    output: &mut String,
) {
    output.push(escape);

    let Some(introducer) = chars.next() else {
        return;
    };
    output.push(introducer);

    match introducer {
        '[' => copy_until(chars, output, |ch| ('\u{40}'..='\u{7e}').contains(&ch)),
        ']' => copy_osc(chars, output),
        _ => {}
    }
}

fn copy_until(
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    output: &mut String,
    mut is_done: impl FnMut(char) -> bool,
) {
    for ch in chars.by_ref() {
        output.push(ch);
        if is_done(ch) {
            break;
        }
    }
}

fn copy_osc(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, output: &mut String) {
    while let Some(ch) = chars.next() {
        output.push(ch);
        if ch == '\u{7}' {
            break;
        }
        if ch == '\x1b' && chars.peek() == Some(&'\\') {
            output.push(chars.next().expect("peeked OSC terminator"));
            break;
        }
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use owo_colors::OwoColorize;

    #[test]
    fn returns_borrowed_text_without_tabs() {
        let normalized = normalize_tabs_if_needed("plain text", TabPolicy::Expand { width: 4 });

        assert!(matches!(normalized, Cow::Borrowed("plain text")));
    }

    #[test]
    fn expands_tabs_to_next_tab_stop() {
        let normalized = normalize_tabs_if_needed("ab\tc", TabPolicy::Expand { width: 4 });

        assert_eq!(normalized, "ab  c");
    }

    #[test]
    fn preserves_tabs_when_configured() {
        let normalized = normalize_tabs_if_needed("a\tb", TabPolicy::Preserve);

        assert!(matches!(normalized, Cow::Borrowed("a\tb")));
    }

    #[test]
    fn ansi_sequences_do_not_advance_tab_columns() {
        let red = prefix_from("x".red().to_string());

        let input = format!("{red}a\tb");
        let normalized = normalize_tabs_if_needed(&input, TabPolicy::Expand { width: 8 });

        assert_eq!(normalized, format!("{red}a       b"));
    }

    #[test]
    fn newlines_reset_tab_columns_and_carriage_returns_are_preserved() {
        let normalized = normalize_tabs_if_needed("abc\n\ta\rb", TabPolicy::Expand { width: 4 });

        assert_eq!(normalized, "abc\n    a\rb");
    }

    #[test]
    fn osc_sequences_do_not_advance_tab_columns() {
        let normalized = normalize_tabs_if_needed(
            "\x1b]8;;https://example.com\u{7}a\tb",
            TabPolicy::Expand { width: 8 },
        );

        assert_eq!(normalized, "\x1b]8;;https://example.com\u{7}a       b");
    }

    #[test]
    fn osc_sequences_terminated_by_st_do_not_advance_tab_columns() {
        let normalized = normalize_tabs_if_needed(
            "\x1b]8;;https://example.com\x1b\\a\tb",
            TabPolicy::Expand { width: 8 },
        );

        assert_eq!(normalized, "\x1b]8;;https://example.com\x1b\\a       b");
    }

    #[test]
    fn non_csi_escape_sequences_are_preserved_without_column_width() {
        let normalized = normalize_tabs_if_needed("\x1bca\tb", TabPolicy::Expand { width: 8 });

        assert_eq!(normalized, "\x1bca       b");
    }

    #[test]
    fn escape_at_end_is_preserved_after_expanding_previous_tabs() {
        let normalized = normalize_tabs_if_needed("a\t\x1b", TabPolicy::Expand { width: 4 });

        assert_eq!(normalized, "a   \x1b");
    }

    fn prefix_from(styled_marker: String) -> String {
        styled_marker
            .split_once('x')
            .expect("styled marker contains marker")
            .0
            .to_owned()
    }
}
