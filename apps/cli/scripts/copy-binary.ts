import { copyFileSync, mkdirSync, renameSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const scripts = dirname(fileURLToPath(import.meta.url));
const name = process.platform === "win32" ? "usemcpkit.exe" : "usemcpkit";
const source = join(scripts, "..", "..", "..", "target", "release", name);
const target = join(scripts, "..", "build", name);
const staged = `${target}.new`;

mkdirSync(dirname(target), { recursive: true });
copyFileSync(source, staged);
renameSync(staged, target);
process.stdout.write(`copied ${source} to ${target}\n`);
