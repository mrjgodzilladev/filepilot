import { chromium } from "@playwright/test";
import { createRequire } from "node:module";
import fs from "node:fs";
import path from "node:path";

const require = createRequire(import.meta.url);
const axePath = require.resolve("axe-core/axe.min.js");
const base = "<REPO>/docs/governance/fp-gov-001/evidence/prototypes";
const shots = path.join(base, "screenshots");
fs.mkdirSync(shots, { recursive: true });

const browser = await chromium.launch({ executablePath: "/usr/bin/chromium" });
const page = await browser.newPage({ viewport: { width: 1360, height: 900 } });
const axeResults = {};

for (const [file, states] of [
  ["direcao-a.html", ["1", "2", "4", "6", "8", "9", "11"]],
  ["modo-b.html", ["3", "4", "5", "6", "7", "10"]],
]) {
  for (const state of states) {
    await page.goto(`file://${base}/${file}`);
    await page.getByRole("button", { name: new RegExp(`^${state} ·`) }).click();
    await page.waitForTimeout(80);
    const key = `${file.replace(".html", "")}-${state}`;
    await page.screenshot({ path: path.join(shots, `${key}.png`), fullPage: true });
    await page.addScriptTag({ path: axePath });
    axeResults[key] = await page.evaluate(async () => {
      const result = await window.axe.run(document, {
        runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"] },
      });
      return result.violations.map((v) => ({ id: v.id, impact: v.impact, nodes: v.nodes.length, help: v.help }));
    });
  }
}

fs.writeFileSync(path.join(base, "axe-prototypes.json"), JSON.stringify(axeResults, null, 2));
await browser.close();
console.log("capturas:", fs.readdirSync(shots).length, "arquivos");
for (const [key, violations] of Object.entries(axeResults)) {
  console.log(key, violations.length ? JSON.stringify(violations) : "sem violações WCAG A/AA");
}
