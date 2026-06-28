# List available commands
_default:
    just --list

# Format Rust code
fmt:
    cargo fmt

# Run unit and doc tests
test:
    cargo test

# Run Clippy with warnings denied
clippy:
    cargo clippy --all-targets -- -D warnings

# Build crate documentation with rustdoc warnings denied
doc:
    RUSTDOCFLAGS='-D warnings' cargo doc --no-deps

# Run the mixed styles example
example:
    cargo run --example mixed_styles

# Compile benchmarks without running them
bench-build:
    cargo bench --bench wrap --no-run

# Run wrap benchmarks
bench:
    cargo bench --bench wrap

# Open the Criterion HTML benchmark report
bench-report:
    open target/criterion/report/index.html

# Report coverage summary excluding inline test modules (requires nightly)
coverage:
    cargo +nightly llvm-cov --summary-only

# Generate an HTML coverage report excluding inline test modules (requires nightly)
coverage-html:
    cargo +nightly llvm-cov --html

# Open the HTML coverage report
coverage-report:
    open target/llvm-cov/html/index.html

# Run the full local validation suite
check: fmt test clippy doc bench-build

# Run validation plus coverage summary
ci: check coverage
