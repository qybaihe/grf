// Warm persistent-browser batch renderer using @mermaid-js/mermaid-cli's renderMermaid API.
// Usage: node benches/mmdc_batch.mjs <puppeteer-config.json> <out_dir> <input1.mmd> [input2.mmd ...]
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const mmdcDir = path.resolve("benches/mmdc/node_modules/@mermaid-js/mermaid-cli");
const pptrMod = createRequire(path.join(mmdcDir, "package.json"))("puppeteer");
const puppeteer = pptrMod.default ?? pptrMod;
const { renderMermaid } = await import(pathToFileURL(path.join(mmdcDir, "src/index.js")));

const [configPath, outDir, ...inputs] = process.argv.slice(2);
const config = JSON.parse(fs.readFileSync(configPath, "utf8"));
fs.mkdirSync(outDir, { recursive: true });

const browser = await puppeteer.launch({
  headless: true,
  executablePath: config.executablePath,
  args: config.args || ["--no-sandbox"],
});
try {
  for (const input of inputs) {
    const def = fs.readFileSync(input, "utf8");
    const stem = path.basename(input, path.extname(input));
    const { data } = await renderMermaid(browser, def, "svg", {
      backgroundColor: "white",
      svgId: "my-svg",
    });
    fs.writeFileSync(path.join(outDir, `${stem}.svg`), data);
  }
} finally {
  await browser.close();
}
