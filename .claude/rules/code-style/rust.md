---
description: Code style for Rust, as the master CLAUDE.md states it
paths:
  - "**/*.rs"
  - "**/Cargo.toml"
---

# Rust code style

Rust follows the same code rules: one entity per file (`snake_case.rs`, `mod.rs` lists and re-exports), constants in the folder's `consts.rs`, `///` docs only, no swallowed errors; `unsafe_code` and every clippy lint are denied workspace-wide, and `cargo fmt --all` is the formatter.
