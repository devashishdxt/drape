use std::borrow::Cow;

use crate::ansi::{self, AnsiMeta, StyleState};

pub(crate) fn rebalance<'a>(
    source: &'a str,
    lines: Vec<Cow<'a, str>>,
    initial_indent: &str,
    subsequent_indent: &str,
) -> Vec<Cow<'a, str>> {
    let meta = AnsiMeta::parse(source);
    let mut sequential_state = StyleState::default();
    let mut balanced = Vec::with_capacity(lines.len());

    for (index, line) in lines.into_iter().enumerate() {
        let indent = if index == 0 {
            initial_indent
        } else {
            subsequent_indent
        };
        let style = LineStyle::for_line(source, &meta, sequential_state, line.as_ref(), indent);
        sequential_state = style.end;
        balanced.push(style.apply_to(line, indent));
    }

    balanced
}

#[derive(Clone, Copy)]
struct LineStyle {
    start: StyleState,
    end: StyleState,
}

impl LineStyle {
    fn for_line(
        source: &str,
        meta: &AnsiMeta,
        fallback_start: StyleState,
        line: &str,
        indent: &str,
    ) -> Self {
        let content = line.strip_prefix(indent).unwrap_or(line);

        if let Some((start, end)) = source_range(source, content) {
            Self {
                start: meta.state_at(start),
                end: meta.state_at(end),
            }
        } else {
            Self {
                start: fallback_start,
                end: ansi::state_after(fallback_start, content),
            }
        }
    }

    fn apply_to<'a>(self, line: Cow<'a, str>, indent: &str) -> Cow<'a, str> {
        let Some(content) = line.as_ref().strip_prefix(indent) else {
            return self.apply_to_unindented(line);
        };

        if indent.is_empty() {
            return self.apply_to_unindented(line);
        }

        let indent_end = ansi::state_after(StyleState::default(), indent);
        if self.is_plain() && indent_end.is_plain() {
            return line;
        }

        let mut balanced = String::with_capacity(
            line.len()
                + indent_end.suffix_len_hint()
                + self.start.prefix_len_hint()
                + self.end.suffix_len_hint(),
        );
        balanced.push_str(indent);
        indent_end.write_suffix(&mut balanced);
        self.start.write_prefix(&mut balanced);
        balanced.push_str(content);
        self.end.write_suffix(&mut balanced);
        Cow::Owned(balanced)
    }

    fn apply_to_unindented<'a>(self, line: Cow<'a, str>) -> Cow<'a, str> {
        if line.is_empty() || self.is_plain() {
            return line;
        }

        let mut balanced = String::with_capacity(
            line.len() + self.start.prefix_len_hint() + self.end.suffix_len_hint(),
        );
        self.start.write_prefix(&mut balanced);
        balanced.push_str(line.as_ref());
        self.end.write_suffix(&mut balanced);
        Cow::Owned(balanced)
    }

    fn is_plain(self) -> bool {
        self.start.is_plain() && self.end.is_plain()
    }
}

fn source_range(source: &str, slice: &str) -> Option<(usize, usize)> {
    let source_start = source.as_ptr() as usize;
    let source_end = source_start + source.len();
    let slice_start = slice.as_ptr() as usize;
    let slice_end = slice_start + slice.len();

    if source_start <= slice_start && slice_end <= source_end {
        let start = slice_start - source_start;
        Some((start, start + slice.len()))
    } else {
        None
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use owo_colors::OwoColorize;

    use crate::test_support::{prefix_from, reset, styled_with_reset};

    use super::*;

    #[test]
    fn maps_borrowed_slice_to_source_byte_range() {
        let source = "hello world";
        let slice = &source[6..];

        assert_eq!(source_range(source, slice), Some((6, 11)));
    }

    #[test]
    fn leaves_plain_lines_borrowed() {
        let source = "hello world";
        let lines = vec![Cow::Borrowed("hello"), Cow::Borrowed("world")];

        let balanced = rebalance(source, lines, "", "");

        assert!(matches!(balanced[0], Cow::Borrowed("hello")));
        assert!(matches!(balanced[1], Cow::Borrowed("world")));
    }

    #[test]
    fn falls_back_to_sequential_parsing_for_owned_lines() {
        let red = prefix_from("x".red().to_string());
        let source = styled_with_reset(&red, "hello world");
        let lines = vec![
            Cow::Owned(format!("{red}hello")),
            Cow::Owned(format!("world{}", reset())),
        ];

        let balanced = rebalance(&source, lines, "", "");

        assert_eq!(
            balanced,
            vec![
                styled_with_reset(&red, "hello"),
                styled_with_reset(&red, "world")
            ]
        );
    }
}
