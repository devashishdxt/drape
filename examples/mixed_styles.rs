use drape::WrapOptions;
use owo_colors::OwoColorize;

fn main() {
    let width = 40;

    let paragraph_one = format!(
        "{} {} {} {}",
        "Drape keeps styled text readable in narrow terminals."
            .bold()
            .blue(),
        "Foreground colors can start on one visual line".red(),
        "and continue safely onto the next.".red(),
        "Background colors are balanced too.".black().on_yellow(),
    );

    let paragraph_two = format!(
        "{} {} {}",
        "The input contains explicit newlines between paragraphs."
            .italic()
            .green(),
        "Those paragraph breaks should remain visible after wrapping."
            .underline()
            .purple(),
        "This sentence is intentionally long so it wraps several times at forty columns.".cyan(),
    );

    let paragraph_three = format!(
        "{} {}",
        "A final paragraph mixes".bold(),
        "bold, bright colors, and underlined text to show style reopening after each wrap."
            .bright_magenta()
            .underline(),
    );

    let text = format!("{paragraph_one}\n\n{paragraph_two}\n\n{paragraph_three}");
    let wrapped = drape::fill(&text, WrapOptions::new(width));

    println!("Wrapped at width {width}:\n");
    println!("{wrapped}");
}
