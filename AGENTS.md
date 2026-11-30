# Contributor and agent guide

- **Purpose, setup and commands:** see [README.md](README.md).
- **Requirements and scope:** see [docs/PRD.md](docs/PRD.md).
- **Style rules:** follow the main repository's
  [CONVENTIONS.md](https://github.com/isomancy-project/isomancy/blob/master/CONVENTIONS.md),
  except where this file says otherwise.

## Differences from the main repository

**Unit tests are kept beside the code**, not in a top-level `tests/` directory:

- A module with tests is a directory. Its code is in `src/<module>/mod.rs`, and
  its tests are in `src/<module>/tests.rs`.
- `mod.rs` ends with the test declaration:

  ```rust
  #[cfg(test)]
  mod tests;
  ```

- A module without its own tests can be a single file, such as
  `src/operations.rs`.
- Tests that cover several modules go in `src/tests.rs`. Shared test helpers go
  in `src/test_utils.rs`.
- Tests for code that must not compile are `compile_fail` doctests. Include the
  expected error code. Only nightly checks it, so run `cargo +nightly test --doc`
  after changing one of these tests.

## Shared tool configuration

`.editorconfig`, `.gitlint`, `clippy.toml` and the `[lints.clippy]` section of
`Cargo.toml` are copied from the main repository, because the tools need them
here. Change shared settings in the main repository first, then copy them here.
