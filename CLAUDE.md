# UseMCPKit

One MCP server that includes the others. This branch (`rework/from-scratch`) rebuilds the project from scratch; the
product design is in `docs/ideas.md`. The owner designs what users see and do: do not invent product text, names or
behavior, ask instead.

## Layout

- `apps/cli` (binary `usemcpkit`): `permissions` opens the web page that lists servers and signs them in; `serve` is the
  MCP server over stdio with the tools `search` and `execute`.
- `apps/client`: the Svelte 5 page, built into one HTML file (`build/index.html`) that the binary embeds.
- `apps/servers`: server definitions in TypeScript (`defineServer`), built by a Vite plugin into one TOML file per server
  (`build/<section>/<name>.toml`) that the binary embeds. A new server needs no Rust change.
- `apps/bindings`: the napi-rs bindings of `crates/manifest`. The definition types (`ServerDefinition`, `Auth`, ...) and
  `definitionToToml`, which checks a definition and writes its TOML, exist once in Rust and reach TypeScript from here:
  never write them again in TypeScript. Its `build/` (native addon and generated `.d.ts`) is not committed; `typecheck`,
  `test` and `build` of `apps/servers` build it first.
- `crates/manifest`: the TOML definition types. `crates/auth`: OAuth sign-in (discovery, registration, PKCE, refresh) and
  the credentials file. `crates/upstream`: a client for remote MCP servers over Streamable HTTP.

## Commands

- Rust: `cargo fmt --all`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`.
- The root `package.json` is a Yarn 4 workspace over `apps/*`, run through Nx (`nx.json`; targets come from each
  package's scripts): `yarn install` once, then `yarn build` (servers and client first, then the release binary into
  `apps/cli/build/usemcpkit`; `build` also runs `typecheck` and `test` first and is cached), `yarn typecheck`,
  `yarn test`. One project: `yarn nx build @usemcpkit/<name>`. No `build/` output is committed: `apps/cli`
  depends on `apps/client` and `apps/servers` (`implicitDependencies`), so Nx builds what the binary embeds first.
  Plain `cargo` commands need those outputs, so run `yarn build` once first; `yarn test` also runs `cargo test`.
- Run with a throwaway home: `USEMCPKIT_HOME=tmp/home` (`tmp/` is git-ignored). The real files are in `~/.usemcpkit`.

## Rules

- Code style rules are in `.claude/rules/code-style/`, one file per technology.
- Every piece of work starts as a task in the UseMCPKit GitHub Project: `.claude/rules/workflow/project-tasks.md`.
- Never print a token or anything else from `credentials.toml`; mask it.
- Never add a `Co-Authored-By` line (or any other attribution trailer) to commit messages.
