/// Configuration for [`wrap`](crate::wrap) and [`fill`](crate::fill).
///
/// `WrapOptions` intentionally mirrors the small, commonly used subset of
/// `textwrap::Options` without exposing `textwrap` as part of this crate's
/// public API. Use [`WrapOptions::new`] for defaults that are close to
/// `textwrap`'s practical defaults, with tabs expanded at width 4.
#[derive(Clone, Debug)]
pub struct WrapOptions<'a> {
    /// Target line width in terminal display columns.
    pub width: usize,
    /// Line ending used to split input paragraphs and join filled output.
    pub line_ending: LineEnding,
    /// Indentation inserted before the first wrapped line.
    pub initial_indent: &'a str,
    /// Indentation inserted before wrapped lines after the first line.
    pub subsequent_indent: &'a str,
    /// Whether words longer than the configured width may be broken.
    pub break_words: bool,
    /// Algorithm used to choose wrap points.
    pub wrap_algorithm: WrapAlgorithm,
    /// Strategy used to find word boundaries.
    pub word_separator: WordSeparator,
    /// Strategy used to split words internally.
    pub word_splitter: WordSplitter,
    /// Policy for handling tab characters before wrapping.
    pub tabs: TabPolicy,
}

impl<'a> WrapOptions<'a> {
    /// Create wrapping options for `width` with drape's default settings.
    ///
    /// Defaults are:
    ///
    /// - LF line endings
    /// - no indentation
    /// - breaking long words enabled
    /// - optimal-fit wrapping
    /// - Unicode line-break word separation
    /// - hyphen splitting enabled
    /// - tab expansion at width 4
    pub const fn new(width: usize) -> Self {
        Self {
            width,
            line_ending: LineEnding::LF,
            initial_indent: "",
            subsequent_indent: "",
            break_words: true,
            wrap_algorithm: WrapAlgorithm::OptimalFit,
            word_separator: WordSeparator::UnicodeBreakProperties,
            word_splitter: WordSplitter::HyphenSplitter,
            tabs: TabPolicy::Expand { width: 4 },
        }
    }
}

/// Line ending convention used for input splitting and filled output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnding {
    /// Line feed (`\n`).
    LF,
    /// Carriage return plus line feed (`\r\n`).
    CRLF,
}

impl LineEnding {
    /// Return this line ending as a string slice.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LF => "\n",
            Self::CRLF => "\r\n",
        }
    }
}

/// Algorithm used by the wrapping backend to choose line breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WrapAlgorithm {
    /// Greedy first-fit wrapping.
    FirstFit,
    /// Optimal-fit wrapping with look-ahead.
    OptimalFit,
}

/// Strategy used to identify word boundaries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordSeparator {
    /// Split words on ASCII spaces.
    AsciiSpace,
    /// Split words using Unicode line-break properties.
    UnicodeBreakProperties,
}

/// Strategy used to split words internally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordSplitter {
    /// Do not split words at hyphens.
    NoHyphenation,
    /// Split words at hyphens when useful for wrapping.
    HyphenSplitter,
}

/// Policy for tab handling before wrapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabPolicy {
    /// Preserve literal tab characters.
    Preserve,
    /// Expand tabs to spaces at the configured tab-stop width.
    Expand {
        /// Distance between tab stops in terminal display columns.
        width: usize,
    },
}

/// Convert a value into [`WrapOptions`].
///
/// This crate owns the trait so callers can pass either a plain `usize` width
/// or a fully configured [`WrapOptions`] to [`crate::wrap`] and [`crate::fill`].
pub trait IntoWrapOptions<'a> {
    /// Convert `self` into wrapping options.
    fn into_wrap_options(self) -> WrapOptions<'a>;
}

impl<'a> IntoWrapOptions<'a> for usize {
    fn into_wrap_options(self) -> WrapOptions<'a> {
        WrapOptions::new(self)
    }
}

impl<'a> IntoWrapOptions<'a> for WrapOptions<'a> {
    fn into_wrap_options(self) -> WrapOptions<'a> {
        self
    }
}

pub(crate) fn to_textwrap_options<'a>(options: &'a WrapOptions<'a>) -> textwrap::Options<'a> {
    textwrap::Options::new(options.width)
        .line_ending(match options.line_ending {
            LineEnding::LF => textwrap::LineEnding::LF,
            LineEnding::CRLF => textwrap::LineEnding::CRLF,
        })
        .initial_indent(options.initial_indent)
        .subsequent_indent(options.subsequent_indent)
        .break_words(options.break_words)
        .wrap_algorithm(match options.wrap_algorithm {
            WrapAlgorithm::FirstFit => textwrap::WrapAlgorithm::FirstFit,
            WrapAlgorithm::OptimalFit => textwrap::WrapAlgorithm::new_optimal_fit(),
        })
        .word_separator(match options.word_separator {
            WordSeparator::AsciiSpace => textwrap::WordSeparator::AsciiSpace,
            WordSeparator::UnicodeBreakProperties => {
                textwrap::WordSeparator::UnicodeBreakProperties
            }
        })
        .word_splitter(match options.word_splitter {
            WordSplitter::NoHyphenation => textwrap::WordSplitter::NoHyphenation,
            WordSplitter::HyphenSplitter => textwrap::WordSplitter::HyphenSplitter,
        })
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn width_converts_to_default_options() {
        let options = 12usize.into_wrap_options();

        assert_eq!(options.width, 12);
        assert_eq!(options.line_ending, LineEnding::LF);
        assert_eq!(options.tabs, TabPolicy::Expand { width: 4 });
    }

    #[test]
    fn line_ending_returns_string_representation() {
        assert_eq!(LineEnding::LF.as_str(), "\n");
        assert_eq!(LineEnding::CRLF.as_str(), "\r\n");
    }

    #[test]
    fn converts_public_options_to_textwrap_options() {
        let mut options = WrapOptions::new(20);
        options.line_ending = LineEnding::CRLF;
        options.initial_indent = "> ";
        options.subsequent_indent = "  ";
        options.break_words = false;
        options.wrap_algorithm = WrapAlgorithm::FirstFit;
        options.word_separator = WordSeparator::AsciiSpace;
        options.word_splitter = WordSplitter::NoHyphenation;

        let textwrap_options = to_textwrap_options(&options);

        assert_eq!(textwrap_options.width, 20);
        assert_eq!(textwrap_options.line_ending, textwrap::LineEnding::CRLF);
        assert_eq!(textwrap_options.initial_indent, "> ");
        assert_eq!(textwrap_options.subsequent_indent, "  ");
        assert!(!textwrap_options.break_words);
        assert_eq!(
            textwrap_options.wrap_algorithm,
            textwrap::WrapAlgorithm::FirstFit
        );
        assert_eq!(
            textwrap_options.word_separator,
            textwrap::WordSeparator::AsciiSpace
        );
        assert_eq!(
            textwrap_options.word_splitter,
            textwrap::WordSplitter::NoHyphenation
        );
    }
}
