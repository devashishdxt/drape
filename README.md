# drape

ANSI-aware text wrapping for terminal output, built on top of [`textwrap`](https://crates.io/crates/textwrap).

`drape` delegates wrapping decisions to `textwrap`, then balances ANSI SGR styles at line boundaries so colors and
other styles continue correctly on the next visual line. Plain text stays fast and can reuse the borrowed lines
returned by `textwrap`.

## Usage

```rust
use owo_colors::OwoColorize;

let text = format!(
    "{} {}",
    "Errors:".bold().red(),
    "something went wrong while rendering a very narrow terminal".yellow(),
);

let wrapped = drape::fill(&text, 24);
println!("{wrapped}");
```

For more control, pass `WrapOptions` instead of a plain width:

```rust
use drape::{LineEnding, WrapOptions};

let mut options = WrapOptions::new(40);
options.initial_indent = "> ";
options.subsequent_indent = "  ";
options.line_ending = LineEnding::LF;

let lines = drape::wrap("styled terminal text", options);
```

See [`examples/mixed_styles.rs`](https://github.com/devashishdxt/drape/blob/main/examples/mixed_styles.rs) for a fuller
terminal styling example.

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
