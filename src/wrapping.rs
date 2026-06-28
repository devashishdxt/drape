use std::borrow::Cow;

use crate::{TabPolicy, WrapOptions, balance, options, tabs};

pub(crate) fn wrap<'a>(text: &'a str, options: &WrapOptions<'a>) -> Vec<Cow<'a, str>> {
    let input = NormalizedText::new(text, options.tabs);
    let textwrap_options = options::to_textwrap_options(options);

    input.wrap_with(&textwrap_options)
}

pub(crate) fn can_fill_with_textwrap(text: &str, tabs: TabPolicy) -> bool {
    !contains_ansi_escape(text) && !tabs_would_expand(text, tabs)
}

struct NormalizedText<'a> {
    content: Cow<'a, str>,
    has_ansi: bool,
}

impl<'a> NormalizedText<'a> {
    fn new(text: &'a str, tabs: TabPolicy) -> Self {
        let content = tabs::normalize_tabs_if_needed(text, tabs);
        let has_ansi = contains_ansi_escape(content.as_ref());

        Self { content, has_ansi }
    }

    fn wrap_with(self, textwrap_options: &textwrap::Options<'_>) -> Vec<Cow<'a, str>> {
        match self.content {
            Cow::Borrowed(source) => Self::wrap_borrowed(source, textwrap_options, self.has_ansi),
            Cow::Owned(source) => Self::wrap_owned(source, textwrap_options, self.has_ansi),
        }
    }

    fn wrap_borrowed(
        source: &'a str,
        textwrap_options: &textwrap::Options<'_>,
        has_ansi: bool,
    ) -> Vec<Cow<'a, str>> {
        let lines = textwrap::wrap(source, textwrap_options);
        if has_ansi {
            balance::rebalance(source, lines)
        } else {
            lines
        }
    }

    fn wrap_owned(
        source: String,
        textwrap_options: &textwrap::Options<'_>,
        has_ansi: bool,
    ) -> Vec<Cow<'a, str>> {
        let lines = textwrap::wrap(source.as_str(), textwrap_options);
        let wrapped = if has_ansi {
            balance::rebalance(source.as_str(), lines)
        } else {
            lines
        };

        wrapped
            .into_iter()
            .map(|line| Cow::Owned(line.into_owned()))
            .collect()
    }
}

fn tabs_would_expand(text: &str, tabs: TabPolicy) -> bool {
    matches!(tabs, TabPolicy::Expand { .. }) && text.contains('\t')
}

fn contains_ansi_escape(text: &str) -> bool {
    memchr::memchr(b'\x1b', text.as_bytes()).is_some()
}
