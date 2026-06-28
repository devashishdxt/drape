use anstyle_parse::{DefaultCharAccumulator, Params, Parser, Perform};

const BOLD: u16 = 1 << 0;
const DIM: u16 = 1 << 1;
const ITALIC: u16 = 1 << 2;
const UNDERLINE: u16 = 1 << 3;
const BLINK: u16 = 1 << 4;
const INVERSE: u16 = 1 << 5;
const HIDDEN: u16 = 1 << 6;
const STRIKETHROUGH: u16 = 1 << 7;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct StyleState {
    effects: u16,
    fg: Option<ColorSpec>,
    bg: Option<ColorSpec>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ColorSpec {
    Ansi(u16),
    Ansi256(u8),
    Rgb(u8, u8, u8),
}

impl StyleState {
    pub(crate) fn is_plain(self) -> bool {
        self == Self::default()
    }

    pub(crate) fn prefix_len_hint(self) -> usize {
        if self.is_plain() { 0 } else { 32 }
    }

    pub(crate) fn suffix_len_hint(self) -> usize {
        if self.is_plain() { 0 } else { 4 }
    }

    pub(crate) fn write_prefix(self, output: &mut String) {
        if self.is_plain() {
            return;
        }

        let mut codes = Vec::new();
        if self.effects & BOLD != 0 {
            codes.push("1".to_owned());
        }
        if self.effects & DIM != 0 {
            codes.push("2".to_owned());
        }
        if self.effects & ITALIC != 0 {
            codes.push("3".to_owned());
        }
        if self.effects & UNDERLINE != 0 {
            codes.push("4".to_owned());
        }
        if self.effects & BLINK != 0 {
            codes.push("5".to_owned());
        }
        if self.effects & INVERSE != 0 {
            codes.push("7".to_owned());
        }
        if self.effects & HIDDEN != 0 {
            codes.push("8".to_owned());
        }
        if self.effects & STRIKETHROUGH != 0 {
            codes.push("9".to_owned());
        }
        if let Some(fg) = self.fg {
            push_color_codes(&mut codes, 38, fg);
        }
        if let Some(bg) = self.bg {
            push_color_codes(&mut codes, 48, bg);
        }

        output.push_str("\x1b[");
        output.push_str(&codes.join(";"));
        output.push('m');
    }

    pub(crate) fn write_suffix(self, output: &mut String) {
        if !self.is_plain() {
            output.push_str("\x1b[0m");
        }
    }

    fn apply_sgr(&mut self, codes: &[u16]) {
        let mut index = 0;
        while index < codes.len() {
            match codes[index] {
                0 => *self = Self::default(),
                1 => self.effects |= BOLD,
                2 => self.effects |= DIM,
                3 => self.effects |= ITALIC,
                4 => self.effects |= UNDERLINE,
                5 | 6 => self.effects |= BLINK,
                7 => self.effects |= INVERSE,
                8 => self.effects |= HIDDEN,
                9 => self.effects |= STRIKETHROUGH,
                22 => self.effects &= !(BOLD | DIM),
                23 => self.effects &= !ITALIC,
                24 => self.effects &= !UNDERLINE,
                25 => self.effects &= !BLINK,
                27 => self.effects &= !INVERSE,
                28 => self.effects &= !HIDDEN,
                29 => self.effects &= !STRIKETHROUGH,
                30..=37 | 90..=97 => self.fg = Some(ColorSpec::Ansi(codes[index])),
                40..=47 | 100..=107 => self.bg = Some(ColorSpec::Ansi(codes[index])),
                39 => self.fg = None,
                49 => self.bg = None,
                38 | 48 => {
                    if let Some((color, consumed)) = parse_extended_color(&codes[index + 1..]) {
                        if codes[index] == 38 {
                            self.fg = Some(color);
                        } else {
                            self.bg = Some(color);
                        }
                        index += consumed;
                    }
                }
                _ => {}
            }
            index += 1;
        }
    }
}

fn push_color_codes(codes: &mut Vec<String>, base: u16, color: ColorSpec) {
    match color {
        ColorSpec::Ansi(code) => codes.push(code.to_string()),
        ColorSpec::Ansi256(value) => codes.push(format!("{base};5;{value}")),
        ColorSpec::Rgb(red, green, blue) => codes.push(format!("{base};2;{red};{green};{blue}")),
    }
}

fn parse_extended_color(codes: &[u16]) -> Option<(ColorSpec, usize)> {
    match codes {
        [5, value, ..] => u8::try_from(*value)
            .ok()
            .map(|value| (ColorSpec::Ansi256(value), 2)),
        [2, red, green, blue, ..] => Some((
            ColorSpec::Rgb(
                u8::try_from(*red).ok()?,
                u8::try_from(*green).ok()?,
                u8::try_from(*blue).ok()?,
            ),
            4,
        )),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub(crate) struct AnsiEvent {
    offset: usize,
    state: StyleState,
}

pub(crate) struct AnsiMeta {
    events: Vec<AnsiEvent>,
}

impl AnsiMeta {
    pub(crate) fn parse(source: &str) -> Self {
        let mut parser = Parser::<DefaultCharAccumulator>::new();
        let mut tracker = StyleTracker::default();

        for (index, byte) in source.bytes().enumerate() {
            tracker.next_offset = index + 1;
            parser.advance(&mut tracker, byte);
        }

        Self {
            events: tracker.events,
        }
    }

    pub(crate) fn state_at(&self, offset: usize) -> StyleState {
        let index = self.events.partition_point(|event| event.offset <= offset);
        index
            .checked_sub(1)
            .map(|index| self.events[index].state)
            .unwrap_or_default()
    }
}

pub(crate) fn state_after(initial: StyleState, text: &str) -> StyleState {
    let mut parser = Parser::<DefaultCharAccumulator>::new();
    let mut tracker = StyleTracker::with_state(initial);

    for (index, byte) in text.bytes().enumerate() {
        tracker.next_offset = index + 1;
        parser.advance(&mut tracker, byte);
    }

    tracker.state
}

#[derive(Default)]
struct StyleTracker {
    state: StyleState,
    events: Vec<AnsiEvent>,
    next_offset: usize,
}

impl StyleTracker {
    fn with_state(state: StyleState) -> Self {
        Self {
            state,
            events: Vec::new(),
            next_offset: 0,
        }
    }

    fn apply_sgr_params(&mut self, params: &Params) {
        let codes = sgr_codes(params);
        let previous = self.state;
        self.state.apply_sgr(&codes);
        if self.state != previous {
            self.events.push(AnsiEvent {
                offset: self.next_offset,
                state: self.state,
            });
        }
    }
}

impl Perform for StyleTracker {
    fn csi_dispatch(&mut self, params: &Params, _intermediates: &[u8], ignore: bool, action: u8) {
        if !ignore && action == b'm' {
            self.apply_sgr_params(params);
        }
    }
}

fn sgr_codes(params: &Params) -> Vec<u16> {
    if params.is_empty() {
        return vec![0];
    }

    params
        .iter()
        .flat_map(|parameter| {
            if parameter.is_empty() {
                vec![0]
            } else {
                parameter.to_vec()
            }
        })
        .collect()
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;
    use owo_colors::{OwoColorize, XtermColors};

    #[test]
    fn tracks_foreground_color_after_sgr_sequence() {
        let red = prefix_from("x".red().to_string());
        let meta = AnsiMeta::parse(&format!("{red}red"));

        let state = meta.state_at(red.len());

        let mut output = String::new();
        state.write_prefix(&mut output);
        assert_eq!(output, red);
    }

    #[test]
    fn reset_returns_state_to_plain() {
        let text = format!("{}plain", "red".red());
        let meta = AnsiMeta::parse(&text);

        assert!(meta.state_at(text.len() - "plain".len()).is_plain());
    }

    #[test]
    fn reopens_extended_colors_compactly() {
        let prefix = prefix_from(
            "x".bold()
                .color(XtermColors::BlazeOrange)
                .on_truecolor(1, 2, 3)
                .to_string(),
        );
        let meta = AnsiMeta::parse(&format!("{prefix}hot"));
        let state = meta.state_at(prefix.len());

        let mut output = String::new();
        state.write_prefix(&mut output);

        assert!(!output.is_empty());
        assert_eq!(state_after(StyleState::default(), &output), state);
    }

    #[test]
    fn reopens_all_tracked_effects_and_background_color() {
        let prefix = prefix_from(
            "x".dimmed()
                .italic()
                .underline()
                .blink()
                .reversed()
                .hidden()
                .strikethrough()
                .black()
                .on_blue()
                .to_string(),
        );
        let meta = AnsiMeta::parse(&format!("{prefix}styled"));
        let state = meta.state_at(prefix.len());

        let mut output = String::new();
        state.write_prefix(&mut output);

        assert!(!output.is_empty());
        assert_eq!(state_after(StyleState::default(), &output), state);
    }

    #[test]
    fn clear_codes_return_state_to_plain() {
        let text = "\x1b[1;2;3;4;5;7;8;9;31;44m\x1b[22;23;24;25;27;28;29;39;49mplain";
        let meta = AnsiMeta::parse(text);

        assert!(meta.state_at(text.len() - "plain".len()).is_plain());
    }

    #[test]
    fn empty_sgr_params_reset_state() {
        let text = format!("{}red\x1b[mplain", prefix_from("x".red().to_string()));
        let meta = AnsiMeta::parse(&text);

        assert!(meta.state_at(text.len() - "plain".len()).is_plain());
    }

    #[test]
    fn unsupported_sgr_codes_and_incomplete_extended_colors_do_not_change_state() {
        let text = "\x1b[999;38;255;48;255mplain";
        let meta = AnsiMeta::parse(text);

        assert!(meta.state_at(text.len()).is_plain());
    }

    fn prefix_from(styled_marker: String) -> String {
        styled_marker
            .split_once('x')
            .expect("styled marker contains marker")
            .0
            .to_owned()
    }
}
