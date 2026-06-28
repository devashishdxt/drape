use std::borrow::Cow;

use crate::ansi::{self, AnsiMeta, StyleState};

pub(crate) fn rebalance<'a>(source: &'a str, lines: Vec<Cow<'a, str>>) -> Vec<Cow<'a, str>> {
    let meta = AnsiMeta::parse(source);
    let mut sequential_state = StyleState::default();
    let mut balanced = Vec::with_capacity(lines.len());

    for line in lines {
        let (start_state, end_state) =
            if let Some((start, end)) = source_range(source, line.as_ref()) {
                (meta.state_at(start), meta.state_at(end))
            } else {
                let start_state = sequential_state;
                let end_state = ansi::state_after(start_state, line.as_ref());
                (start_state, end_state)
            };
        sequential_state = end_state;

        if line.is_empty() || (start_state.is_plain() && end_state.is_plain()) {
            balanced.push(line);
            continue;
        }

        let mut owned = String::with_capacity(
            line.len() + start_state.prefix_len_hint() + end_state.suffix_len_hint(),
        );
        start_state.write_prefix(&mut owned);
        owned.push_str(line.as_ref());
        end_state.write_suffix(&mut owned);
        balanced.push(Cow::Owned(owned));
    }

    balanced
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
    use super::*;
    use owo_colors::OwoColorize;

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

        let balanced = rebalance(source, lines);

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

        let balanced = rebalance(&source, lines);

        assert_eq!(
            balanced,
            vec![
                styled_with_reset(&red, "hello"),
                styled_with_reset(&red, "world")
            ]
        );
    }

    fn styled_with_reset(prefix: &str, text: &str) -> String {
        format!("{prefix}{text}{}", reset())
    }

    fn prefix_from(styled_marker: String) -> String {
        styled_marker
            .split_once('x')
            .expect("styled marker contains marker")
            .0
            .to_owned()
    }

    fn reset() -> String {
        "x".bold()
            .to_string()
            .split_once('x')
            .expect("styled marker contains marker")
            .1
            .to_owned()
    }
}
