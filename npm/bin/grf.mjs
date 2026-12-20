#!/usr/bin/env node
import { spawnSync } from "node:child_process";

const bin = process.env.GRF_BIN || "grf";
const res = spawnSync(bin, process.argv.slice(2), { stdio: "inherit" });

if (res.error) {
  console.error(
    `grf native binary not found (${res.error.message}).\n` +
      "Install it in one line:\n" +
      "  curl -fsSL https://raw.githubusercontent.com/qybaihe/grf/main/install.sh | sh -s -- --setup\n" +
      "Or set GRF_BIN=/path/to/grf"
  );
  process.exit(1);
}
process.exit(res.status ?? 1);
