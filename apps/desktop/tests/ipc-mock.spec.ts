import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

/**
 * IPC MOCKADO: injeta o objeto que o @tauri-apps/api usa (`__TAURI_INTERNALS__`)
 * antes do carregamento da página. Isso exercita o código real do frontend e a
 * serialização da API, mas NÃO é o runtime Tauri nem o backend Rust.
 */
type Call = { cmd: string; args: Record<string, unknown> | undefined };
type MockFailure = { command: string; value: unknown };

const snapshot = {
  root_id: 1,
  scanned_at_unix_ms: 1_750_000_000_000,
  entries: 3,
  regular_files: 3,
  directories: 0,
  symlinks: 0,
  other: 0,
  errors: 0,
  error_samples: [],
  truncated: false,
  cancelled: false,
};

async function installMock(page: Page, failure?: MockFailure): Promise<void> {
  await page.addInitScript((fail) => {
    const calls: Call[] = [];
    (window as unknown as { __fpCalls: Call[] }).__fpCalls = calls;
    (window as unknown as { __TAURI_INTERNALS__: unknown }).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: Record<string, unknown>) => {
        calls.push({ cmd, args });
        if (fail && cmd === fail.command) throw fail.value;
        switch (cmd) {
          case "list_roots":
            return [{ id: 1, label: "fixture" }];
          case "start_scan":
            return {
              operation_id: 7,
              root_id: 1,
              state: "running",
              entries: 0,
              errors: 0,
              visited: 0,
              snapshot: null,
              detail: null,
            };
          case "scan_status":
            return {
              operation_id: 7,
              root_id: 1,
              state: "done",
              entries: 3,
              errors: 0,
              visited: 3,
              snapshot: {
                root_id: 1,
                scanned_at_unix_ms: 1_750_000_000_000,
                entries: 3,
                regular_files: 3,
                directories: 0,
                symlinks: 0,
                other: 0,
                errors: 0,
                error_samples: [],
                truncated: false,
                cancelled: false,
              },
              detail: null,
            };
          case "search_entries":
            return {
              snapshot: {
                root_id: 1,
                scanned_at_unix_ms: 1,
                entries: 3,
                regular_files: 3,
                directories: 0,
                symlinks: 0,
                other: 0,
                errors: 0,
                error_samples: [],
                truncated: false,
                cancelled: false,
              },
              matched: 2,
              returned: 2,
              limited: false,
              entries: [
                { path: "a/relatorio.txt", kind: "regular", size: 30, modified_ns: 0, nlink: 1 },
                {
                  path: { "$fp-bytes-hex": "6e616f2dff2e747874" },
                  kind: "regular",
                  size: 3,
                  modified_ns: 0,
                  nlink: 1,
                },
              ],
            };
          case "storage_inventory":
            return {
              snapshot: {
                root_id: 1,
                scanned_at_unix_ms: 1,
                entries: 3,
                regular_files: 3,
                directories: 0,
                symlinks: 0,
                other: 0,
                errors: 0,
                error_samples: [],
                truncated: false,
                cancelled: false,
              },
              inventory: {
                total_entries: 3,
                regular_files: 3,
                directories: 0,
                symlinks: 0,
                other_entries: 0,
                apparent_bytes: 36,
                unique_bytes: 36,
                hardlink_savings: 0,
                by_extension: { txt: { files: 3, bytes: 36 } },
              },
            };
          case "find_duplicates":
            return {
              snapshot: {
                root_id: 1,
                scanned_at_unix_ms: 1,
                entries: 3,
                regular_files: 3,
                directories: 0,
                symlinks: 0,
                other: 0,
                errors: 0,
                error_samples: [],
                truncated: false,
                cancelled: false,
              },
              report: {
                candidate_groups: 1,
                groups: [
                  {
                    size: 3,
                    confidence: "exact_content",
                    content: { hex: "abc" },
                    paths: ["a.txt", "b.txt"],
                    reasons: ["hash de conteúdo idêntico"],
                  },
                ],
                hashed_files: 2,
                errors: [],
                potential_reclaim_bytes: 3,
                truncated: false,
                skipped_hardlinks: 0,
                skipped_over_limit: 0,
              },
              destructive_action_taken: false,
            };
          case "preview_plan":
            return {
              snapshot: {
                root_id: 1,
                scanned_at_unix_ms: 1,
                entries: 3,
                regular_files: 3,
                directories: 0,
                symlinks: 0,
                other: 0,
                errors: 0,
                error_samples: [],
                truncated: false,
                cancelled: false,
              },
              summary: {
                total: 2,
                ok: 1,
                blocked: 1,
                requires_human: 1,
                by_status: { OK: 1, CONFLICT_DEST_EXISTS: 1 },
                by_risk: { low: 2 },
                source_bytes: 33,
                required_space_bytes: 0,
                executable_ordered: 1,
              },
              markdown:
                "### Prévia do plano\n\n**NENHUMA ALTERAÇÃO FOI FEITA.**\n\n| # | Status |\n|---|---|\n| 1 | `OK` |",
              items: [],
              rejected: [],
            };
          default:
            throw `comando inesperado no mock: ${cmd}`;
        }
      },
    };
  }, failure);
}

async function calls(page: Page): Promise<Call[]> {
  return page.evaluate(() => (window as unknown as { __fpCalls: Call[] }).__fpCalls);
}

test.describe("workspace com IPC mockado (não é o runtime Tauri)", () => {
  test("exibe raiz, progresso e resultado da varredura assíncrona", async ({ page }) => {
    await installMock(page);
    await page.goto("/");
    await expect(page.getByLabel("Raiz autorizada")).toHaveValue("1");
    await expect(page.getByRole("option", { name: "fixture (#1)" })).toBeAttached();
    await page.getByRole("button", { name: "Iniciar varredura" }).click();
    const progress = page.locator(".ws-progress");
    await expect(progress).toBeVisible();
    await expect(progress).toContainText("done", { timeout: 10_000 });
    await expect(page.getByText("Entradas").first()).toBeVisible();
    const results = await new AxeBuilder({ page }).analyze();
    const serious = results.violations.filter(
      (violation) => violation.impact === "serious" || violation.impact === "critical",
    );
    expect(serious, JSON.stringify(serious.map((v) => v.id))).toEqual([]);
  });

  test("pesquisa envia o contrato documentado e trata caminho não-UTF8", async ({ page }) => {
    await installMock(page);
    await page.goto("/");
    await page.getByLabel("Pesquisar por nome").fill("rel");
    await page.getByLabel("Extensões").fill("txt, md");
    await page.getByRole("button", { name: "Pesquisar" }).click();
    await expect(page.getByRole("table", { name: /Arquivos e pastas/ })).toBeVisible();
    await expect(page.getByText("(não-UTF8) 6e616f2dff2e747874")).toBeVisible();
    const searchCall = (await calls(page)).find((call) => call.cmd === "search_entries");
    expect(searchCall).toBeTruthy();
    expect(searchCall?.args?.rootId).toBe(1);
    const filters = searchCall?.args?.filters as Record<string, unknown>;
    expect(filters.name_contains).toBe("rel");
    expect(filters.extensions).toEqual(["txt", "md"]);
    expect(filters.include_hidden).toBe(true);
    // camelCase dentro do DTO aninhado seria rejeitado pelo serde do backend
    expect(filters.nameContains).toBeUndefined();
  });

  test("erro do IPC vira alerta acessível", async ({ page }) => {
    await installMock(page, {
      command: "storage_inventory",
      value: "falha simulada em storage_inventory",
    });
    await page.goto("/");
    await page.getByRole("button", { name: "Inventário" }).click();
    const alert = page.getByRole("alert");
    await expect(alert).toBeVisible();
    await expect(alert).toContainText("falha simulada em storage_inventory");
  });

  test("erro tipado do backend é exibido com código", async ({ page }) => {
    await installMock(page, {
      command: "find_duplicates",
      value: { code: "READ_FAILED", message: "leitura falhou" },
    });
    await page.goto("/");
    await page.getByRole("button", { name: "Duplicatas" }).click();
    const alert = page.getByRole("alert");
    await expect(alert).toBeVisible();
    await expect(alert).toContainText("READ_FAILED: leitura falhou");
  });
});
