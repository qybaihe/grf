// Render side-by-side comparison cards (grf left, mermaid-cli right) to PNG via system Chrome.
// Usage: node benches/composite_shot.mjs <puppeteer-config.json> <spec.json>
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";

const [configPath, specPath] = process.argv.slice(2);
const config = JSON.parse(fs.readFileSync(configPath, "utf8"));
const cards = JSON.parse(fs.readFileSync(specPath, "utf8"));
const pptrMod = createRequire(path.resolve("benches/mmdc/node_modules/puppeteer/package.json"))("puppeteer");
const puppeteer = pptrMod.default ?? pptrMod;

function inlineSvg(file) {
  let s = fs.readFileSync(file, "utf8");
  // Normalize to responsive width/height 100% inside a fixed-height panel so both scale identically.
  s = s.replace(/<svg\b([^>]*)>/, (_m, attrs) => {
    const cleaned = attrs
      .replace(/\swidth="[^"]*"/g, "")
      .replace(/\sheight="[^"]*"/g, "")
      .replace(/\sstyle="[^"]*max-width:[^"]*"/g, "");
    return `<svg${cleaned} width="100%" height="100%" preserveAspectRatio="xMidYMid meet" style="display:block">`;
  });
  return s;
}

const browser = await puppeteer.launch({
  headless: true,
  executablePath: config.executablePath,
  args: config.args || ["--no-sandbox"],
});
try {
  const page = await browser.newPage();
  for (const card of cards) {
    const panelW = Math.min(Math.max(Math.ceil(card.panel_width || 900), 520), 1100);
    const panelH = Math.min(Math.max(Math.ceil(card.panel_height || 700), 360), 1200);
    const html = `<!doctype html><html><head><meta charset="utf-8"><style>
      * { box-sizing: border-box; }
      body { margin: 0; font-family: -apple-system, BlinkMacSystemFont, "Helvetica Neue", Arial, sans-serif; background: #f6f8fa; color: #1f2328; }
      .card { width: ${panelW * 2 + 36}px; padding: 12px; }
      .hdr { display: flex; justify-content: space-between; align-items: baseline; padding: 4px 4px 10px; }
      .title { font-size: 16px; font-weight: 650; }
      .meta { font-size: 12px; color: #57606a; }
      .row { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
      .pane { background: #fff; border: 1px solid #d0d7de; border-radius: 8px; overflow: hidden; }
      .tag { padding: 6px 10px; font-size: 12px; font-weight: 600; border-bottom: 1px solid #eaeef2; background: #fbfcfd; display:flex; justify-content:space-between; }
      .tag.grf { color: #0a5c36; }
      .tag.mmdc { color: #5a32a3; }
      .canvas { width: ${panelW}px; height: ${panelH}px; padding: 8px; }
    </style></head><body><div class="card">
      <div class="hdr"><span class="title">${card.title}</span><span class="meta">${card.meta}</span></div>
      <div class="row">
        <div class="pane"><div class="tag grf"><span>grf (pure Rust)</span><span>${card.grf_badge}</span></div><div class="canvas">${inlineSvg(card.grf_svg)}</div></div>
        <div class="pane"><div class="tag mmdc"><span>mermaid-cli (Chromium)</span><span>${card.mmdc_badge}</span></div><div class="canvas">${inlineSvg(card.mmdc_svg)}</div></div>
      </div>
    </div></body></html>`;
    const htmlPath = path.resolve(`${card.out_png}.html`);
    fs.writeFileSync(htmlPath, html);
    await page.setViewport({ width: panelW * 2 + 40, height: panelH + 120, deviceScaleFactor: 1.5 });
    await page.goto(pathToFileURL(htmlPath).href, { waitUntil: "load" });
    const el = await page.$(".card");
    await el.screenshot({ path: card.out_png });
    fs.unlinkSync(htmlPath);
  }
} finally {
  await browser.close();
}
