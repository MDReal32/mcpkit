---
description: Code style for Rust, as the master CLAUDE.md states it
paths:
  - "**/*.rs"
  - "**/Cargo.toml"
---

# Rust code style

Rust is organized by domain. Each domain is a folder in the crate's `src/` with its own `mod.rs`, which lists the modules and re-exports the domain's public items; the crate's `lib.rs` re-exports the public API from the domains. Files of different domains do not share a folder, and a folder is never named after a layer.

Rust follows the same code rules: one entity per file (`snake_case.rs`, `mod.rs` lists and re-exports), constants in the folder's `consts.rs`, `///` docs only, no swallowed errors; `unsafe_code` and every clippy lint are denied workspace-wide, and `cargo fmt --all` is the formatter.
