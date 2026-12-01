import { defineServer } from "@usemcpkit/core";
import { NOTES_REPO_COMMIT, NOTES_REPO_URL } from "./const";

export const notes = defineServer({
  name: "notes",
  category: "orgs/apple",
  version: "1.0.0",
  description:
    "Apple Notes through the community MCP server by sweetrb (github.com/sweetrb/apple-notes-mcp), cloned on first use into ~/.usemcpkit/repos/orgs/apple/notes and run locally with its bundled build: it drives Notes.app through AppleScript, so it works on macOS only and needs git and Node.js 20 or later on PATH. It reads and changes your real notes, folders and accounts, so allow only the tools you trust. macOS asks to let the client automate Notes the first time it is used.",
  baseUrl: "https://www.apple.com",
  upstream: {
    type: "stdio",
    command: "node",
    args: ["{repo}/build/index.js"],
    repo: {
      url: NOTES_REPO_URL,
      ref: NOTES_REPO_COMMIT,
    },
  },
  tools: [],
});
