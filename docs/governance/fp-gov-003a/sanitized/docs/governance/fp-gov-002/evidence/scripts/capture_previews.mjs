import { chromium } from "@playwright/test";
import { createRequire } from "node:module";
import fs from "node:fs";
import path from "node:path";

const require = createRequire(import.meta.url);
const axePath = require.resolve("axe-core/axe.min.js");
const base = "<REPO>/docs/governance/fp-gov-002/evidence";
const preview = path.join(base, "prototypes", "preview");
const shots = path.join(base, "screenshots", "previews");
fs.mkdirSync(shots, { recursive: true });

const browser = await chromium.launch({ executablePath: "/usr/bin/chromium" });
const page = await browser.newPage({ viewport: { width: 1360, height: 900 } });
const axeResults = {};
const files = [
  ["d1.html", "d1"],
  ["d2.html", "d2"],
  ["d3.html", "d3"],
];

for (const [file, dir] of files) {
  await page.goto(`file://${preview}/${file}`);
  await page.addScriptTag({ path: axePath });
  const buttons = page.locator(".state-nav button");
  const count = await buttons.count();
  for (let i = 0; i < count; i++) {
    await buttons.nth(i).click();
    await page.waitForTimeout(35);
    const id = await buttons.nth(i).getAttribute("data-state");
    const key = `${dir}-${String(i + 1).padStart(2, "0")}-${id}`;
    await page.screenshot({ path: path.join(shots, `${key}.png`), fullPage: true });
    axeResults[key] = await page.evaluate(async () => {
      const result = await window.axe.run(document, {
        runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"] },
      });
      return result.violations.map((v) => ({ id: v.id, impact: v.impact, nodes: v.nodes.length }));
    });
  }
}

fs.writeFileSync(path.join(base, "axe-preview-results.json"), JSON.stringify(axeResults, null, 2));

const cards = Object.keys(axeResults)
  .map(
    (key) =>
      `<figure><img src="${key}.png" alt="${key}"><figcaption>${key}${axeResults[key].length ? " · ⚠" : " · axe ok"}</figcaption></figure>`,
  )
  .join("\n");
const sheet = `<!doctype html><html lang="pt-BR"><head><meta charset="utf-8"><title>Contact sheet</title>
<style>body{font-family:system-ui,sans-serif;background:#f3f0e9;color:#20262b;margin:0;padding:1rem}h1{font-size:1.2rem}
.grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:.7rem}figure{margin:0;background:#fff;border:1px solid #d7d0c4;border-radius:8px;padding:.35rem}
img{width:100%;display:block;border:1px solid #e6e0d5}figcaption{font-size:.72rem;color:#5c6a72;padding-top:.2rem}</style></head>
<body><h1>FP-GOV-002 · contact sheet das três direções (54 estados)</h1><div class="grid">${cards}</div></body></html>`;
fs.writeFileSync(path.join(shots, "contact-sheet.html"), sheet);
await page.goto(`file://${shots}/contact-sheet.html`);
await page.screenshot({ path: path.join(shots, "contact-sheet.png"), fullPage: true });

await browser.close();
const violations = Object.entries(axeResults).filter(([, v]) => v.length);
console.log(`estados capturados: ${Object.keys(axeResults).length}`);
console.log(`estados com violações axe: ${violations.length}`);
for (const [key, list] of violations) console.log(key, JSON.stringify(list));
