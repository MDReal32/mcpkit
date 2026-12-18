# Ideas (temporary, to be extended)

## Pitch

Connect everything once. Your AI stays fast.

- Too many MCP servers bloat the model: hundreds of tool definitions in every conversation. mcpkit shows two tools
  (`search` and `execute`) and the model finds the rest on demand: less context, lower cost, better tool choice.
- Setup is repeated for every client and server. With mcpkit it is one install, then sign in once.
- Credentials are scattered across many JSON files. mcpkit is one place to see them and reconnect.
- Servers drift. A new server or a fix reaches everyone within the hour, with no reinstall.
- Corporate systems (self-hosted Jira, GitLab) are covered, which general tools skip.

## Ideas

1. One MCP that includes other MCPs.
2. Servers grouped by sections, with deeper levels.
3. Self-update: a main process runs all servers in a helper process that can update itself. No schedule: it checks
   every hour in the background while running.
4. Manifests update independently of the binary: a published manifest appears in mcpkit without a release.
5. Claude uses mcpkit first, before the browser and other tools.
6. A list of all servers with their permissions and token state (tokens never shown), with connect and reconnect.
7. A local web app, not a window. It opens by asking Claude, by the `/mcpkit permissions` command, by the CLI
   `mcpkit permissions`, or by URL.
8. It fixes the user's business problems.

## Product flow

1. Install: one command adds a single "mcpkit" entry to the user's AI clients.
2. First use: the user asks Claude for something. Claude uses mcpkit first. If the server is not connected, Claude
   opens the mcpkit web page by itself, the user signs in, and the browser returns to the same Claude conversation,
   which continues.
3. Daily use: the user asks in plain words and mcpkit finds the right server and section. Before an action, the user
   sees a permission form saying what is about to happen. If the user chose auto, mcpkit acts without asking, by the
   user's saved preferences and selected options.
4. Permissions page: all servers in sections, each with sign-in state and connect/reconnect (tokens never shown).
   Opens by asking Claude, `/mcpkit permissions`, the CLI `mcpkit permissions`, or a URL.
5. Updates: mcpkit updates itself in the background, checking hourly while running. New manifests appear on their own.

## Permissions

- The session mode (Claude Code hooks carry `permission_mode`: default, plan, acceptEdits, auto, dontAsk,
  bypassPermissions) decides whether the user is asked first. mcpkit follows it where the client exposes it and uses
  its own setting as the fallback. Claude first; other agents later.
- What a server may do is set at sign-in, when the server offers scopes. mcpkit only reflects what was granted.
- Servers without scopes (a fixed token, a forwarded MCP) need mcpkit's own limits on top. Not designed yet.
- The tool name in the client's prompt is `mcp__<server>__<tool>`; both parts are ours to name. Splitting `execute`
  into read and change tools would let a prompt or hook tell them apart. Not decided.

## First server: Cloudflare

- Sign-in is OAuth with dynamic client registration (DCR), nothing else: no API tokens, no token pages.
- When a call fails for a missing scope (`insufficient_scope`), Claude opens the mcpkit permissions page on the
  Cloudflare entry, which says what is missing.
- Its "Go to permissions" button starts the OAuth sign-in again for the missing scope and opens Cloudflare's consent
  screen. The browser returns to the same Claude conversation and Claude retries.
- Open: whether the consent screen can preselect one scope or only offers Cloudflare's presets.

## Cloud git servers (cloud only, not self-hosted)

- GitLab (gitlab.com): OAuth with DCR, same pattern as Cloudflare. Endpoint `https://gitlab.com/api/v4/mcp`, scope
  `mcp` set at registration. Open: whether scopes can be picked at consent.
- GitLab DCR versions (from a mirror of the docs, verify on docs.gitlab.com): experiment in 18.3 behind feature flags,
  beta in 18.6 with the flags removed (practical minimum for self-hosted), MCP protocol versions 2025-03-26 and
  2025-06-18 in 18.7, now generally available. Self-hosted admins can turn DCR off. GitLab has an open issue to
  replace DCR with Client ID Metadata Documents, so the method may change.
- GitHub (github.com): a pre-registered OAuth app that we register ourselves, since DCR is not documented there.
- Later: users can add their own OAuth clients for self-hosted servers, with a domain.

## Technical direction

- Rust for the runner and server (decided).
- The permissions web app is `apps/client`: Svelte 5 with Vite, built into one HTML file
  (`apps/client/build/index.html`, committed) that the Rust binary embeds. Rebuild it with `yarn build` in that folder.
  Astro was considered and not chosen: one interactive page does not need it.
- The core stays generic: a server is a definition (data) and never needs per-server Rust. Anything new becomes one
  generic capability usable by every server. Cloudflare is the first definition and the test of that rule.
- Server definitions are written in TypeScript in `apps/servers` (`defineServer`, one folder per server under
  `src/servers/<category>/<name>/`, listed in `src/servers/registry.ts`). A Vite plugin (`apps/servers/plugins/
  toml-manifests`) validates them and writes one TOML file per server into `apps/servers/build` (committed). Fields:
  `name`, `title`, `section`, `[connect]` (type `remote` with a `url`; a `repo` type comes later), `[auth]` (type
  `dcr`). The Rust binary embeds that whole folder, so a new server needs no Rust change.
- First base: only Cloudflare and mcpkit. After it, all 18+ old servers move into the new design with as little new
  Rust as possible.
- The old code is not read during design; the comparison comes later.

## Decisions

- The permissions UI covers all servers, not one.
- Opened from a session (one Claude conversation), permissions are saved for that session only. Opened elsewhere,
  they are global.

## Open

- Which business problem comes first (a concrete example from daily work).
- What "permissions" shows: what each server may do (read, write, delete), or only whether it is signed in.
