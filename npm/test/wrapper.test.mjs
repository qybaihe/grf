import test from "node:test";
import assert from "node:assert/strict";
import { renderSvg, renderPng, lintJson, autofix, version } from "../index.js";

const MMD = "flowchart LR\n  A([Start]) --> B[End]";

test("version matches package", () => {
  assert.equal(version(), "0.1.0");
});

test("renderSvg produces standalone SVG (WASM or Node CLI fallback)", async () => {
  const svg = await renderSvg(MMD, "editorial");
  assert.ok(svg.includes("<svg"));
});

test("renderPng produces PNG signature", async () => {
  const png = await renderPng(MMD, "editorial", 1);
  assert.deepEqual(Array.from(png.slice(0, 8)), [137, 80, 78, 71, 13, 10, 26, 10]);
});

test("lintJson returns valid JSON report", async () => {
  const report = JSON.parse(await lintJson(MMD, "editorial"));
  assert.ok(report.report ?? report.summary);
});

test("autofix preserves semantics", async () => {
  const res = await autofix(MMD, "editorial");
  assert.equal(res.semantics_preserved, true);
  assert.ok(res.mermaid.includes("flowchart"));
});
