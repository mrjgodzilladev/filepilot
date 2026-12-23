#!/usr/bin/env node
/**
 * Cobertura do frontend por bytes de JavaScript executados (CDP do Chromium).
 *
 * NÃO é cobertura de linhas Svelte/TypeScript: mede o bundle servido pelo Vite,
 * sem source maps, com IPC mockado (não é runtime Tauri). Ainda assim distingue
 * código exercitado de código morto no caminho de UI.
 *
 * Uso: node scripts/frontend-coverage.mjs [--out arquivo.json]
 * Sobe o Vite sozinho em http://localhost:1420 e o encerra ao final.
 */
import { spawn } from "node:child_process";
import { existsSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname } from "node:path";
import { chromium } from "playwright";

const BASE = "http://localhost:1420";
const args = process.argv.slice(2);
const outIndex = args.indexOf("--out");
const out = outIndex >= 0 ? args[outIndex + 1] : null;

function waitFor(url, timeoutMs = 40_000) {
  const deadline = Date.now() + timeoutMs;
  return new Promise((resolve, reject) => {
    const tick = async () => {
      try {
        await fetch(url);
        resolve();
      } catch {
        if (Date.now() > deadline) reject(new Error(`servidor não respondeu: ${url}`));
        else setTimeout(tick, 300);
      }
    };
    void tick();
  });
}

// Mock do transporte Tauri: exercita o painel real no navegador, claramente
// rotulado como mock (não é o backend Rust nem o runtime Tauri).
const MOCK = () => {
  const snapshot = {
    root_id: 1, scanned_at_unix_ms: 1, entries: 4, regular_files: 4, directories: 0,
    symlinks: 0, other: 0, errors: 0, error_samples: [], truncated: false, cancelled: false,
  };
  window.__TAURI_INTERNALS__ = {
    invoke: async (cmd) => {
      switch (cmd) {
        case "list_roots": return [{ id: 1, label: "fixture" }];
        case "start_scan": return { operation_id: 1, root_id: 1, state: "running", entries: 0, errors: 0, visited: 0, snapshot: null, detail: null };
        case "scan_status": return { operation_id: 1, root_id: 1, state: "done", entries: 4, errors: 0, visited: 4, snapshot, detail: null };
        case "search_entries": return { snapshot, matched: 2, returned: 2, limited: false, entries: [
          { path: "a/relatorio.txt", kind: "regular", size: 10, modified_ns: 0, nlink: 1 },
          { path: { "$fp-bytes-hex": "ff" }, kind: "regular", size: 2, modified_ns: 0, nlink: 1 },
        ] };
        case "storage_inventory": return { snapshot, inventory: { total_entries: 4, regular_files: 4, directories: 0, symlinks: 0, other_entries: 0, apparent_bytes: 40, unique_bytes: 40, hardlink_savings: 0, by_extension: { txt: { files: 4, bytes: 40 } } } };
        case "find_duplicates": return { snapshot, report: { candidate_groups: 1, groups: [{ size: 10, confidence: "exact_content", content: { hex: "aa" }, paths: ["a", "b"], reasons: [] }], hashed_files: 2, errors: [], potential_reclaim_bytes: 10, truncated: false, skipped_hardlinks: 0, skipped_over_limit: 0 }, destructive_action_taken: false };
        case "preview_plan": return { snapshot, summary: { total: 1, ok: 1, blocked: 0, requires_human: 0, source_bytes: 10, required_space_bytes: 0, executable_ordered: 1 }, markdown: "### Prévia\n\n**NENHUMA ALTERAÇÃO FOI FEITA.**", items: [], rejected: [] };
        default: throw `comando inesperado: ${cmd}`;
      }
    },
  };
};

function merge(intervals) {
  const sorted = intervals.sort((a, b) => a[0] - b[0]);
  const out = [];
  for (const [start, end] of sorted) {
    const last = out[out.length - 1];
    if (last && start <= last[1]) last[1] = Math.max(last[1], end);
    else out.push([start, end]);
  }
  return out;
}

function coveredBytes(entry) {
  const positive = [];
  const negative = [];
  for (const fn of entry.functions ?? []) {
    for (const range of fn.ranges ?? []) {
      (range.count > 0 ? positive : negative).push([range.startOffset, range.endOffset]);
    }
  }
  // V8 aninha faixas: blocos não executados são "buracos" dentro de funções
  // executadas. Coberto = união(positivas) − união(negativas).
  const covered = merge(positive);
  const holes = merge(negative);
  let total = 0;
  for (const [start, end] of covered) {
    let segments = [[start, end]];
    for (const [hStart, hEnd] of holes) {
      const next = [];
      for (const [s, e] of segments) {
        if (hEnd <= s || hStart >= e) {
          next.push([s, e]);
          continue;
        }
        if (hStart > s) next.push([s, hStart]);
        if (hEnd < e) next.push([hEnd, e]);
      }
      segments = next;
    }
    total += segments.reduce((sum, [s, e]) => sum + (e - s), 0);
  }
  return Math.min(total, entry.source?.length ?? total);
}

const vite = spawn("npm", ["run", "dev"], {
  cwd: new URL("..", import.meta.url).pathname,
  stdio: "ignore",
  detached: true,
});
let browser;
try {
  await waitFor(BASE);
  browser = await chromium.launch(
    existsSync("/usr/bin/chromium") ? { executablePath: "/usr/bin/chromium" } : {},
  );
  const page = await browser.newPage();
  await page.addInitScript(MOCK);
  await page.coverage.startJSCoverage({ resetOnNavigation: false });
  await page.goto(BASE);
  await page.getByRole("heading", { level: 1 }).waitFor();

  // Exercita estados: scan/progresso, pesquisa, inventário, duplicatas, prévia.
  await page.getByRole("button", { name: "Iniciar varredura" }).click();
  await page.waitForTimeout(700);
  await page.getByLabel("Pesquisar por nome").fill("rel");
  await page.getByLabel("Extensões").fill("txt");
  await page.getByRole("button", { name: "Pesquisar" }).click();
  await page.getByRole("button", { name: "Inventário" }).click();
  await page.getByRole("button", { name: "Duplicatas" }).click();
  await page.getByLabel(/Prévia de movimentação/).fill("destino");
  await page.getByRole("button", { name: "Gerar prévia" }).click();
  await page.waitForTimeout(400);

  // Teclado, diálogo e temas.
  await page.getByRole("button", { name: /Resolver conflito/ }).click();
  await page.keyboard.press("Escape");
  await page.getByRole("radio", { name: "Alto contraste" }).check();
  await page.getByRole("button", { name: "200%" }).click();
  await page.keyboard.press("Tab");

  const coverage = await page.coverage.stopJSCoverage();
  const entries = coverage
    .filter((entry) => entry.url.startsWith(BASE) && entry.url.includes("/src/"))
    .map((entry) => {
      const total = entry.source?.length ?? 0;
      const used = coveredBytes(entry);
      return {
        url: entry.url.replace(BASE, ""),
        total_bytes: total,
        covered_bytes: used,
        percent: total > 0 ? Number(((used / total) * 100).toFixed(2)) : 0,
      };
    })
    .sort((a, b) => a.url.localeCompare(b.url));
  const total = entries.reduce((sum, entry) => sum + entry.total_bytes, 0);
  const covered = entries.reduce((sum, entry) => sum + entry.covered_bytes, 0);
  const summary = {
    method: "V8/CDP JS coverage via Playwright Chromium; IPC mockado; sem source maps",
    limitation: "não é cobertura de linhas Svelte/TS nem runtime Tauri",
    entries,
    total_bytes: total,
    covered_bytes: covered,
    percent: total > 0 ? Number(((covered / total) * 100).toFixed(2)) : 0,
  };
  console.log(`| módulo | coberto | total | % |`);
  console.log(`|---|---:|---:|---:|`);
  for (const entry of entries) {
    console.log(`| ${entry.url} | ${entry.covered_bytes} | ${entry.total_bytes} | ${entry.percent}% |`);
  }
  console.log(`TOTAL: ${covered}/${total} bytes = ${summary.percent}%`);
  if (out) {
    mkdirSync(dirname(out), { recursive: true });
    writeFileSync(out, JSON.stringify(summary, null, 2) + "\n");
    console.log(`JSON: ${out}`);
  }
} finally {
  if (browser) await browser.close();
  try {
    process.kill(-vite.pid);
  } catch {
    vite.kill();
  }
}
