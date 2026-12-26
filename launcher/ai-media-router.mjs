#!/usr/bin/env node
// Runs the release binary of this package's version, installing it on first use.
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync } from "node:fs";
import { constants } from "node:os";
import { fileURLToPath } from "node:url";

import { binary } from "./install.mjs";

if (!existsSync(binary)) {
  // Detached, so a download slower than the client's startup timeout still completes for the next start.
  const installer = spawn(process.execPath, [fileURLToPath(new URL("install.mjs", import.meta.url))], {
    detached: true,
    stdio: ["ignore", "ignore", "inherit"],
    windowsHide: true,
  });
  const [code] = await once(installer, "exit");
  if (code !== 0) process.exit(1);
}

const child = spawn(binary, process.argv.slice(2), { stdio: "inherit" });
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.on(signal, () => child.kill(signal));
child.on("error", (error) => {
  console.error(`ai-media-router: ${error.message}`);
  process.exit(1);
});
child.on("exit", (code, signal) => process.exit(code ?? 128 + constants.signals[signal]));
