#![cfg_attr(coverage_nightly, coverage(off))]

use std::borrow::Cow;

use owo_colors::OwoColorize;

pub(crate) fn owned(lines: Vec<Cow<'_, str>>) -> Vec<String> {
    lines.into_iter().map(Cow::into_owned).collect()
}

pub(crate) fn styled_with_reset(prefix: &str, text: &str) -> String {
    format!("{prefix}{text}{}", reset())
}

pub(crate) fn prefix_from(styled_marker: String) -> String {
    styled_marker
        .split_once('x')
        .expect("styled marker contains marker")
        .0
        .to_owned()
}

pub(crate) fn reset() -> String {
    "x".bold()
        .to_string()
        .split_once('x')
        .expect("styled marker contains marker")
        .1
        .to_owned()
}
