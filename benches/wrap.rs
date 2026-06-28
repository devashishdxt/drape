use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use drape::{TabPolicy, WrapOptions, wrap};

struct WrapCase {
    name: &'static str,
    text: String,
    options: WrapOptions<'static>,
}

fn wrap_benchmarks(c: &mut Criterion) {
    let cases = wrap_cases();
    let mut group = c.benchmark_group("wrap");

    for case in &cases {
        group.throughput(Throughput::Bytes(case.text.len() as u64));
        group.bench_with_input(
            BenchmarkId::new(case.name, case.options.width),
            case,
            |b, case| {
                b.iter(|| {
                    wrap(
                        black_box(case.text.as_str()),
                        black_box(case.options.clone()),
                    )
                })
            },
        );
    }

    group.finish();
}

fn wrap_cases() -> Vec<WrapCase> {
    let plain = repeated(
        "Drape keeps text wrapping close to textwrap while preserving terminal styles.",
        40,
    );
    let one_ansi_span = sgr("31", &plain);
    let ansi_per_word = plain
        .split_whitespace()
        .enumerate()
        .map(|(index, word)| {
            sgr(
                match index % 6 {
                    0 => "31",
                    1 => "32",
                    2 => "33",
                    3 => "34",
                    4 => "35",
                    _ => "36",
                },
                word,
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mixed_styles = repeated(
        &format!(
            "{} {} {} {}",
            sgr("1;34", "Bold blue text starts the sentence."),
            sgr("3;32", "Italic green text follows."),
            sgr("4;38;5;202", "Underlined 256-color text wraps."),
            sgr(
                "30;48;2;240;220;120",
                "RGB background text closes each line."
            ),
        ),
        25,
    );
    let multiline = format!(
        "{}\n\n{}\n{}",
        sgr(
            "31",
            &repeated(
                "First paragraph keeps red active across explicit line breaks.",
                12
            )
        ),
        sgr(
            "32",
            &repeated(
                "Second paragraph keeps green active after a blank line.",
                12
            )
        ),
        sgr(
            "34",
            &repeated(
                "Third paragraph gives the benchmark another styled region.",
                12
            )
        ),
    );
    let tabs = repeated("alpha\tbeta\tgamma\tdelta wraps after tab expansion", 40);

    let mut preserve_tabs = WrapOptions::new(72);
    preserve_tabs.tabs = TabPolicy::Preserve;

    vec![
        WrapCase {
            name: "plain_paragraph",
            text: plain,
            options: WrapOptions::new(72),
        },
        WrapCase {
            name: "one_ansi_span",
            text: one_ansi_span,
            options: WrapOptions::new(72),
        },
        WrapCase {
            name: "ansi_per_word",
            text: ansi_per_word,
            options: WrapOptions::new(72),
        },
        WrapCase {
            name: "mixed_ansi_styles",
            text: mixed_styles,
            options: WrapOptions::new(72),
        },
        WrapCase {
            name: "multiline_styled_paragraphs",
            text: multiline,
            options: WrapOptions::new(72),
        },
        WrapCase {
            name: "tabs_expanded",
            text: tabs.clone(),
            options: WrapOptions::new(72),
        },
        WrapCase {
            name: "tabs_preserved",
            text: tabs,
            options: preserve_tabs,
        },
    ]
}

fn repeated(text: &str, count: usize) -> String {
    std::iter::repeat_n(text, count)
        .collect::<Vec<_>>()
        .join(" ")
}

fn sgr(codes: &str, text: &str) -> String {
    format!("\x1b[{codes}m{text}\x1b[0m")
}

criterion_group!(benches, wrap_benchmarks);
criterion_main!(benches);
