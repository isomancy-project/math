# Isomancy Math

A Rust library for vectors, matrices, transforms and rotations that checks
coordinate spaces at compile time. It is part of
[Isomancy](https://github.com/isomancy-project/isomancy) but does not depend on
the engine.

## Setup

Install [Rust](https://rustup.rs) with the `clippy` and `rustfmt` components.
The minimum version is set by `rust-version` in [Cargo.toml](Cargo.toml).

## Build and test

```bash
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

## Usage

Add the library as a Git dependency. Replace `<tag>` with a tag from the
[tags page](https://github.com/isomancy-project/math/tags):

```toml
[dependencies]
isomancy-math = { git = "https://github.com/isomancy-project/math", tag = "<tag>" }
```

For an API overview with examples, run `cargo doc --open` or see
[src/lib.rs](src/lib.rs).

## Documentation

- [docs/PRD.md](docs/PRD.md): goals, scope and requirements
- [AGENTS.md](AGENTS.md): rules for contributors and coding agents

## License

Licensed under either the [MIT license](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE), at your option.
