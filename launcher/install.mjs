// Downloads this version's binary from the GitHub release and checks it against SHA256SUMS.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const { version, repository } = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8"));
const repo = repository.url.replace(/^git\+/, "").replace(/\.git$/, "");
const windows = process.platform === "win32";
const targets = {
  "linux-x64": "x86_64-unknown-linux-gnu",
  "linux-arm64": "aarch64-unknown-linux-gnu",
  "darwin-x64": "x86_64-apple-darwin",
  "darwin-arm64": "aarch64-apple-darwin",
  "win32-x64": "x86_64-pc-windows-msvc",
};

export const binary = join(cacheDir(), "ai-media-router", version, windows ? "ai-media-router.exe" : "ai-media-router");

function cacheDir() {
  if (windows) return process.env.LOCALAPPDATA ?? join(homedir(), "AppData", "Local");
  if (process.platform === "darwin") return join(homedir(), "Library", "Caches");
  return process.env.XDG_CACHE_HOME || join(homedir(), ".cache");
}

async function download(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`);
  return Buffer.from(await response.arrayBuffer());
}

async function install() {
  const target = targets[`${process.platform}-${process.arch}`];
  if (!target) throw new Error(`no binary for ${process.platform}-${process.arch}; build it with cargo install --git ${repo}`);
  const name = `ai-media-router-v${version}-${target}`;
  const archive = name + (windows ? ".zip" : ".tar.gz");
  const release = `${repo}/releases/download/v${version}`;

  const sums = (await download(`${release}/SHA256SUMS`)).toString();
  const bytes = await download(`${release}/${archive}`);
  const sha256 = createHash("sha256").update(bytes).digest("hex");
  if (!sums.split(/\r?\n/).some((line) => line === `${sha256}  ${archive}` || line === `${sha256} *${archive}`)) {
    throw new Error(`checksum mismatch for ${archive}`);
  }

  const dir = dirname(binary);
  mkdirSync(dir, { recursive: true });
  const work = mkdtempSync(join(dir, "download-"));
  try {
    writeFileSync(join(work, archive), bytes);
    // Windows ships bsdtar, which also reads zip files.
    const tar = windows ? join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe") : "tar";
    const { status, error } = spawnSync(tar, ["-xf", archive], { cwd: work, stdio: ["ignore", "ignore", "inherit"] });
    if (status !== 0) throw error ?? new Error(`cannot extract ${archive}`);
    const extracted = join(work, name, windows ? "ai-media-router.exe" : "ai-media-router");
    chmodSync(extracted, 0o755);
    try {
      renameSync(extracted, binary);
    } catch (error) {
      // Another process finished the same install first.
      if (!existsSync(binary)) throw error;
    }
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await install().catch((error) => {
    console.error(`ai-media-router: install failed: ${error.message}`);
    process.exit(1);
  });
}
