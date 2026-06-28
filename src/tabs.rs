use std::borrow::Cow;

use crate::TabPolicy;

const ESC: char = '\x1b';
const BEL: char = '\u{7}';
const CSI_INTRODUCER: char = '[';
const OSC_INTRODUCER: char = ']';
const ST_TERMINATOR: char = '\\';

type Chars<'a> = std::iter::Peekable<std::str::Chars<'a>>;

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

    Cow::Owned(TabNormalizer::normalize(input, width))
}

struct TabNormalizer {
    output: String,
    column: usize,
    tab_width: usize,
}

impl TabNormalizer {
    fn normalize(input: &str, tab_width: usize) -> String {
        let mut normalizer = Self {
            output: String::with_capacity(input.len()),
            column: 0,
            tab_width,
        };
        let mut chars = input.chars().peekable();

        while let Some(ch) = chars.next() {
            normalizer.copy_next(ch, &mut chars);
        }

        normalizer.output
    }

    fn copy_next(&mut self, ch: char, chars: &mut Chars<'_>) {
        match ch {
            ESC => self.copy_escape_sequence(chars),
            '\t' => self.expand_tab(),
            '\n' => self.copy_newline(),
            '\r' => self.output.push(ch),
            _ => self.copy_printable(ch),
        }
    }

    fn expand_tab(&mut self) {
        let spaces = self.tab_width - (self.column % self.tab_width);
        self.output.extend(std::iter::repeat_n(' ', spaces));
        self.column += spaces;
    }

    fn copy_newline(&mut self) {
        self.output.push('\n');
        self.column = 0;
    }

    fn copy_printable(&mut self, ch: char) {
        self.output.push(ch);
        self.column += display_width(ch);
    }

    fn copy_escape_sequence(&mut self, chars: &mut Chars<'_>) {
        self.output.push(ESC);

        let Some(introducer) = chars.next() else {
            return;
        };
        self.output.push(introducer);

        match introducer {
            CSI_INTRODUCER => self.copy_until(chars, is_csi_final_byte),
            OSC_INTRODUCER => self.copy_osc(chars),
            _ => {}
        }
    }

    fn copy_until(&mut self, chars: &mut Chars<'_>, mut is_done: impl FnMut(char) -> bool) {
        for ch in chars.by_ref() {
            self.output.push(ch);
            if is_done(ch) {
                break;
            }
        }
    }

    fn copy_osc(&mut self, chars: &mut Chars<'_>) {
        while let Some(ch) = chars.next() {
            self.output.push(ch);
            if ch == BEL {
                break;
            }
            if ch == ESC && chars.peek() == Some(&ST_TERMINATOR) {
                self.output
                    .push(chars.next().expect("peeked OSC terminator"));
                break;
            }
        }
    }
}

fn display_width(ch: char) -> usize {
    let mut buffer = [0; 4];
    textwrap::core::display_width(ch.encode_utf8(&mut buffer))
}

fn is_csi_final_byte(ch: char) -> bool {
    ('\u{40}'..='\u{7e}').contains(&ch)
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use owo_colors::OwoColorize;

    use crate::test_support::prefix_from;

    use super::*;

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
}
