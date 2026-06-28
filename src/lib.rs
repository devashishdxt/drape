#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

//! ANSI-aware text wrapping built on top of [`textwrap`].
//!
//! `drape` lets `textwrap` make the wrapping decisions, then adds the
//! minimum extra output needed to keep ANSI SGR styles balanced across the
//! produced lines. Plain text without tab expansion stays on a fast path that
//! returns the same borrowed lines as `textwrap` where possible.
//!
//! # Examples
//!
//! ```
//! use owo_colors::OwoColorize;
//!
//! let text = "hello world".red().to_string();
//! let lines = drape::wrap(&text, 6);
//!
//! assert_eq!(lines.len(), 2);
//! ```

use std::borrow::Cow;

mod ansi;
mod balance;
mod options;
mod tabs;

pub use options::{
    IntoWrapOptions, LineEnding, TabPolicy, WordSeparator, WordSplitter, WrapAlgorithm, WrapOptions,
};

/// Wrap text while preserving active ANSI SGR styles across produced lines.
///
/// Wrapping decisions are delegated to `textwrap`; `drape` only normalizes tabs
/// according to [`WrapOptions::tabs`] and balances active ANSI SGR styles at
/// line boundaries.
///
/// The `options` argument accepts either a [`WrapOptions`] value or a plain
/// `usize` width.
pub fn wrap<'a, Opt>(text: &'a str, options: Opt) -> Vec<Cow<'a, str>>
where
    Opt: IntoWrapOptions<'a>,
{
    let options = options.into_wrap_options();
    let normalized = tabs::normalize_tabs_if_needed(text, options.tabs);
    let has_ansi = memchr::memchr(b'\x1b', normalized.as_ref().as_bytes()).is_some();
    let textwrap_options = options::to_textwrap_options(&options);

    match normalized {
        Cow::Borrowed(source) => {
            let lines = textwrap::wrap(source, &textwrap_options);
            if has_ansi {
                balance::rebalance(source, lines)
            } else {
                lines
            }
        }
        Cow::Owned(source) => {
            let lines = textwrap::wrap(source.as_str(), &textwrap_options);
            if has_ansi {
                balance::rebalance(source.as_str(), lines)
                    .into_iter()
                    .map(|line| Cow::Owned(line.into_owned()))
                    .collect()
            } else {
                lines
                    .into_iter()
                    .map(|line| Cow::Owned(line.into_owned()))
                    .collect()
            }
        }
    }
}

/// Fill text by wrapping it and joining lines with the configured line ending.
///
/// This is equivalent to calling [`wrap`] and joining the returned lines with
/// [`WrapOptions::line_ending`]. Plain text without ANSI and without tab
/// expansion uses `textwrap::fill` directly.
pub fn fill<'a, Opt>(text: &str, options: Opt) -> String
where
    Opt: IntoWrapOptions<'a>,
{
    let options = options.into_wrap_options();
    let has_ansi = memchr::memchr(b'\x1b', text.as_bytes()).is_some();
    let has_tabs_to_expand =
        matches!(options.tabs, TabPolicy::Expand { .. }) && text.contains('\t');

    if !has_ansi && !has_tabs_to_expand {
        return textwrap::fill(text, options::to_textwrap_options(&options));
    }

    let line_ending = options.line_ending.as_str();
    let lines = wrap(text, options);
    let content_len: usize = lines.iter().map(|line| line.len()).sum();
    let separators_len = line_ending
        .len()
        .saturating_mul(lines.len().saturating_sub(1));
    let mut result = String::with_capacity(content_len + separators_len);

    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            result.push_str(line_ending);
        }
        result.push_str(line);
    }

    result
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use owo_colors::{OwoColorize, XtermColors};

    #[test]
    fn plain_text_wrap_matches_textwrap() {
        let text = "Memory safety without garbage collection.";

        let drape_lines = wrap(text, 15);
        let textwrap_lines = textwrap::wrap(text, 15);

        assert_eq!(drape_lines, textwrap_lines);
    }

    #[test]
    fn active_ansi_style_is_closed_and_reopened_across_wrapped_lines() {
        let red = prefix_from("x".red().to_string());
        let text = styled_with_reset(&red, "hello world");

        let lines = wrap(&text, 6);

        assert_eq!(
            owned(lines),
            vec![
                styled_with_reset(&red, "hello"),
                styled_with_reset(&red, "world")
            ]
        );
    }

    #[test]
    fn reset_before_wrap_point_prevents_reopening() {
        let red = prefix_from("x".red().to_string());
        let text = format!("{} blue", styled_with_reset(&red, "red"));

        let lines = wrap(&text, 5);

        assert_eq!(
            owned(lines),
            vec![styled_with_reset(&red, "red"), "blue".to_owned()]
        );
    }

    #[test]
    fn extended_256_color_reopens_across_wrapped_lines() {
        let orange = prefix_from("x".color(XtermColors::BlazeOrange).to_string());
        let text = styled_with_reset(&orange, "hot cold");

        let lines = wrap(&text, 4);

        assert_eq!(
            owned(lines),
            vec![
                styled_with_reset(&orange, "hot"),
                styled_with_reset(&orange, "cold")
            ]
        );
    }

    #[test]
    fn rgb_color_reopens_across_wrapped_lines() {
        let rgb = prefix_from("x".truecolor(1, 2, 3).to_string());
        let text = styled_with_reset(&rgb, "hot cold");

        let lines = wrap(&text, 4);

        assert_eq!(
            owned(lines),
            vec![
                styled_with_reset(&rgb, "hot"),
                styled_with_reset(&rgb, "cold")
            ]
        );
    }

    #[test]
    fn fill_joins_balanced_lines_with_configured_line_ending() {
        let red = prefix_from("x".red().to_string());
        let mut options = WrapOptions::new(6);
        options.line_ending = LineEnding::CRLF;

        let filled = fill(&styled_with_reset(&red, "hello world"), options);

        assert_eq!(
            filled,
            format!(
                "{}\r\n{}",
                styled_with_reset(&red, "hello"),
                styled_with_reset(&red, "world")
            )
        );
    }

    #[test]
    fn explicit_newlines_preserve_style_across_visual_lines() {
        let red = prefix_from("x".red().to_string());
        let text = styled_with_reset(&red, "first\nsecond");

        let lines = wrap(&text, 20);

        assert_eq!(
            owned(lines),
            vec![
                styled_with_reset(&red, "first"),
                styled_with_reset(&red, "second")
            ]
        );
    }

    #[test]
    fn blank_lines_from_explicit_newlines_stay_empty() {
        let red = prefix_from("x".red().to_string());
        let text = styled_with_reset(&red, "first\n\nsecond");

        let lines = wrap(&text, 20);

        assert_eq!(
            owned(lines),
            vec![
                styled_with_reset(&red, "first"),
                "".to_owned(),
                styled_with_reset(&red, "second")
            ]
        );
    }

    #[test]
    fn tabs_expand_before_wrapping() {
        let text = "a\tb";

        let lines = wrap(text, 20);

        assert_eq!(lines, vec!["a   b"]);
    }

    #[test]
    fn plain_text_without_tabs_or_ansi_returns_borrowed_lines() {
        let lines = wrap("hello world", 20);

        assert!(matches!(lines[0], Cow::Borrowed("hello world")));
    }

    #[test]
    fn ansi_text_with_tabs_is_owned_and_balanced_after_tab_expansion() {
        let red = prefix_from("x".red().to_string());
        let text = styled_with_reset(&red, "a\tb");

        let lines = wrap(&text, 2);

        assert_eq!(
            owned(lines.clone()),
            vec![styled_with_reset(&red, "a"), styled_with_reset(&red, "b")]
        );
        assert!(matches!(lines[0], Cow::Owned(_)));
    }

    #[test]
    fn plain_fill_matches_textwrap_fast_path() {
        let text = "Memory safety without garbage collection.";

        assert_eq!(fill(text, 15), textwrap::fill(text, 15));
    }

    fn owned(lines: Vec<Cow<'_, str>>) -> Vec<String> {
        lines.into_iter().map(Cow::into_owned).collect()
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
