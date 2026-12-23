#!/usr/bin/env node
/*
 * Avalia D4 com axe e captura screenshots dos 18 estados.
 * Executar de qualquer diretório com NODE_PATH apontando para
 * apps/desktop/node_modules (usa playwright e axe-core já instalados).
 *
 *   NODE_PATH=apps/desktop/node_modules node docs/governance/fp-gov-002b/evidence/scripts/capture_d4.cjs
 */
const path = require("path");
const fs = require("fs");
const { chromium } = require("playwright");
const AxeBuilder = require("@axe-core/playwright").default;

const ROOT = path.resolve(__dirname, "..");
const HTML = path.join(ROOT, "preview", "d4.html");
const SHOTS = path.join(ROOT, "screenshots");
const AXE = path.join(ROOT, "axe-d4-results.json");

(async () => {
  fs.mkdirSync(SHOTS, { recursive: true });
  const browser = await chromium.launch({ executablePath: "/usr/bin/chromium" });
  const context = await browser.newContext({ viewport: { width: 1360, height: 900 } });
  const page = await context.newPage();
  await page.goto("file://" + HTML);
  const states = await page.$$eval(".state-nav button", (buttons) =>
    buttons.map((b) => b.dataset.state),
  );
  const results = {};
  let index = 0;
  for (const state of states) {
    index += 1;
    await page.click(`.state-nav button[data-state="${state}"]`);
    await page.waitForTimeout(60);
    const report = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
      .analyze();
    results[state] = report.violations.map((v) => ({
      id: v.id,
      impact: v.impact,
      nodes: v.nodes.length,
    }));
    const file = `d4-${String(index).padStart(2, "0")}-${state}.png`;
    await page.screenshot({ path: path.join(SHOTS, file), fullPage: true });
    console.log(`${file}: ${results[state].length} violação(ões)`);
  }
  fs.writeFileSync(AXE, JSON.stringify(results, null, 1));
  const total = Object.values(results).reduce((sum, v) => sum + v.length, 0);
  console.log(`estados: ${states.length} · violações totais: ${total}`);
  await browser.close();
})();
