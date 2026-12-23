<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onDestroy, onMount } from "svelte";

  // No navegador (Playwright/Vite puro) não existe backend Tauri: o painel
  // declara isso e não chama IPC. A tabela fictícia acima continua sendo demo.
  const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

  type FpPath = string | { "$fp-bytes-hex": string };
  type EntryKind =
    | "regular"
    | "directory"
    | "symlink"
    | "fifo"
    | "socket"
    | "device"
    | "other";

  type RootInfo = { id: number; label: string };
  type Snapshot = {
    root_id: number;
    scanned_at_unix_ms: number;
    entries: number;
    regular_files: number;
    directories: number;
    symlinks: number;
    other: number;
    errors: number;
    error_samples: string[];
    truncated: boolean;
    cancelled: boolean;
  };
  type EntryView = {
    path: FpPath;
    kind: EntryKind;
    size: number;
    modified_ns: number;
    nlink: number;
  };
  type SearchView = {
    snapshot: Snapshot;
    matched: number;
    returned: number;
    limited: boolean;
    entries: EntryView[];
  };
  type InventoryView = {
    snapshot: Snapshot;
    inventory: {
      total_entries: number;
      regular_files: number;
      directories: number;
      symlinks: number;
      other_entries: number;
      apparent_bytes: number;
      unique_bytes: number;
      hardlink_savings: number;
      by_extension: Record<string, { files: number; bytes: number }>;
    };
  };
  type DuplicateGroup = {
    size: number;
    confidence: "exact_content" | "same_size_only";
    content: { hex: string } | null;
    paths: FpPath[];
    reasons: string[];
  };
  type DuplicatesView = {
    snapshot: Snapshot;
    report: {
      candidate_groups: number;
      groups: DuplicateGroup[];
      hashed_files: number;
      errors: { path: FpPath; detail: string }[];
      potential_reclaim_bytes: number;
      truncated: boolean;
      skipped_hardlinks: number;
      skipped_over_limit: number;
    };
    destructive_action_taken: boolean;
  };
  type PlanPreview = {
    snapshot: Snapshot;
    summary: {
      total: number;
      ok: number;
      blocked: number;
      requires_human: number;
      source_bytes: number;
      required_space_bytes: number;
      executable_ordered: number;
    };
    markdown: string;
    items: {
      status: string;
      kind: string;
      src: FpPath;
      dst: FpPath;
      reasons: string[];
      risk: string;
      exec_order: number | null;
    }[];
    rejected: string[];
  };

  type OperationView = {
    operation_id: number;
    root_id: number;
    state: "running" | "done" | "cancelled" | "failed";
    entries: number;
    errors: number;
    visited: number;
    snapshot: Snapshot | null;
    detail: string | null;
  };

  let roots = $state<RootInfo[]>([]);
  let rootId = $state<number | null>(null);
  let snapshot = $state<Snapshot | null>(null);
  let query = $state("");
  let extension = $state("");
  let results = $state<SearchView | null>(null);
  let inventory = $state<InventoryView | null>(null);
  let duplicates = $state<DuplicatesView | null>(null);
  let plan = $state<PlanPreview | null>(null);
  let destDir = $state("");
  let status = $state("");
  let error = $state("");
  let busy = $state(false);
  let operationId = $state<number | null>(null);
  let operation = $state<OperationView | null>(null);
  let pollTimer: ReturnType<typeof setInterval> | null = null;

  const selectedRoot = $derived(roots.find((root) => root.id === rootId));

  onMount(() => {
    if (inTauri) void refreshRoots();
  });

  onDestroy(() => {
    if (pollTimer) clearInterval(pollTimer);
  });

  function showPath(path: FpPath): string {
    return typeof path === "string" ? path : `(não-UTF8) ${path["$fp-bytes-hex"]}`;
  }

  function formatSize(bytes: number): string {
    if (bytes >= 1_073_741_824) return `${(bytes / 1_073_741_824).toFixed(2)} GiB`;
    if (bytes >= 1_048_576) return `${(bytes / 1_048_576).toFixed(2)} MiB`;
    if (bytes >= 1024) return `${(bytes / 1024).toFixed(2)} KiB`;
    return `${bytes} B`;
  }

  function formatDate(ns: number): string {
    return new Date(ns / 1e6).toLocaleString();
  }

  function describeError(err: unknown): string {
    if (typeof err === "string") return err;
    if (err && typeof err === "object") {
      const typed = err as { code?: unknown; message?: unknown };
      if (typeof typed.message === "string") {
        return typeof typed.code === "string" ? `${typed.code}: ${typed.message}` : typed.message;
      }
    }
    return String(err);
  }

  async function call<T>(command: string, args?: Record<string, unknown>): Promise<T | null> {
    busy = true;
    error = "";
    try {
      return await invoke<T>(command, args);
    } catch (err) {
      error = describeError(err);
      return null;
    } finally {
      busy = false;
    }
  }

  async function refreshRoots() {
    const list = await call<RootInfo[]>("list_roots");
    if (list) {
      roots = list;
      if (rootId === null && list.length > 0) rootId = list[0].id;
      status = `${list.length} raiz(es) autorizada(s).`;
    }
  }

  async function startScan() {
    if (rootId === null) return;
    const started = await call<OperationView>("start_scan", { rootId });
    if (!started) return;
    operationId = started.operation_id;
    operation = started;
    status = `Varredura #${started.operation_id} iniciada.`;
    if (pollTimer) clearInterval(pollTimer);
    pollTimer = setInterval(async () => {
      if (operationId === null) return;
      try {
        const view = await invoke<OperationView>("scan_status", { operationId });
        operation = view;
        if (view.state !== "running") {
          if (pollTimer) clearInterval(pollTimer);
          pollTimer = null;
          if (view.snapshot) snapshot = view.snapshot;
          status =
            view.state === "failed"
              ? `Varredura falhou: ${view.detail ?? "erro desconhecido"}.`
              : `Varredura ${view.state}: ${view.entries} entrada(s), ${view.errors} erro(s).`;
        }
      } catch (err) {
        if (pollTimer) clearInterval(pollTimer);
        pollTimer = null;
        error = describeError(err);
      }
    }, 250);
  }

  async function cancelScan() {
    if (operationId === null) return;
    const wasRunning = await call<boolean>("cancel_scan", { operationId });
    status = wasRunning
      ? "Cancelamento solicitado; aguardando a varredura parar."
      : "A varredura já havia terminado.";
  }

  async function search() {
    if (rootId === null) return;
    const filters = {
      name_contains: query.length > 0 ? query : null,
      extensions: extension
        .split(",")
        .map((part) => part.trim())
        .filter((part) => part.length > 0),
      include_hidden: true,
    };
    const view = await call<SearchView>("search_entries", { rootId, filters });
    if (view) {
      results = view;
      snapshot = view.snapshot;
      status = `${view.matched} resultado(s); ${view.returned} exibido(s)${view.limited ? " (limitado)" : ""}.`;
    }
  }

  async function loadInventory() {
    if (rootId === null) return;
    const view = await call<InventoryView>("storage_inventory", { rootId });
    if (view) {
      inventory = view;
      snapshot = view.snapshot;
      status = `Inventário: ${view.inventory.regular_files} arquivo(s), ${formatSize(view.inventory.unique_bytes)} únicos.`;
    }
  }

  async function findDuplicates() {
    if (rootId === null) return;
    const view = await call<DuplicatesView>("find_duplicates", {
      rootId,
      request: { max_files: 500, max_file_bytes: 33_554_432 },
    });
    if (view) {
      duplicates = view;
      snapshot = view.snapshot;
      status = `${view.report.groups.length} grupo(s) de possíveis duplicatas; nada foi apagado.`;
    }
  }

  async function previewPlan() {
    if (rootId === null || !results || destDir.trim().length === 0) {
      status = "Pesquise primeiro e informe a pasta de destino relativa.";
      return;
    }
    const view = await call<PlanPreview>("preview_plan", {
      rootId,
      request: {
        dest_dir: destDir.trim(),
        names: results.entries.map((entry) => entry.path),
      },
    });
    if (view) {
      plan = view;
      snapshot = view.snapshot;
      status = `Prévia: ${view.summary.ok} apto(s), ${view.summary.blocked} bloqueado(s). Nada foi executado.`;
    }
  }
</script>

<section class="workspace" aria-labelledby="workspace-title">
  <h2 id="workspace-title">Workspace real <span class="count">somente leitura</span></h2>

  {#if !inTauri}
    <p class="banner" role="note">
      Modo navegador: sem backend Tauri. Os dados acima são fictícios; esta seção
      só opera dentro do aplicativo desktop com raízes autorizadas pelo operador.
    </p>
  {:else}
    <p class="banner" role="note">
      Nenhum comando desta seção move, renomeia ou apaga arquivos. Caminhos são
      relativos à raiz autorizada; IDs de raiz são opacos.
    </p>

    <div class="ws-row">
      <label for="ws-root">Raiz autorizada</label>
      <select id="ws-root" bind:value={rootId}>
        {#each roots as root (root.id)}
          <option value={root.id}>{root.label} (#{root.id})</option>
        {/each}
      </select>
      <button type="button" onclick={refreshRoots} disabled={busy}>Atualizar raízes</button>
      <button type="button" onclick={startScan} disabled={busy || rootId === null}>
        Iniciar varredura
      </button>
      <button
        type="button"
        onclick={cancelScan}
        disabled={operationId === null || operation?.state !== "running"}
      >
        Cancelar varredura
      </button>
    </div>

    {#if operation}
      <p class="ws-progress">
        Varredura #{operation.operation_id}: <strong>{operation.state}</strong>
        · {operation.entries} entrada(s) · {operation.errors} erro(s) ·
        {operation.visited} visitada(s)
      </p>
    {/if}

    {#if roots.length === 0}
      <p class="banner" role="note">
        Nenhuma raiz autorizada. Inicie o aplicativo com <code>--root &lt;pasta&gt;</code>
        ou <code>FP_WORKSPACE_ROOTS</code>.
      </p>
    {/if}

    <div class="ws-row">
      <label for="ws-query">Pesquisar por nome</label>
      <input id="ws-query" bind:value={query} placeholder="parte do nome" />
      <label for="ws-ext">Extensões</label>
      <input id="ws-ext" bind:value={extension} placeholder="pdf, txt" />
      <button type="button" onclick={search} disabled={busy || rootId === null}>Pesquisar</button>
      <button type="button" onclick={loadInventory} disabled={busy || rootId === null}>
        Inventário
      </button>
      <button type="button" onclick={findDuplicates} disabled={busy || rootId === null}>
        Duplicatas
      </button>
    </div>

    {#if snapshot}
      <dl class="ws-stats" aria-label="Resumo do snapshot">
        <div><dt>Raiz</dt><dd>{selectedRoot?.label ?? snapshot.root_id}</dd></div>
        <div><dt>Entradas</dt><dd>{snapshot.entries}</dd></div>
        <div><dt>Arquivos</dt><dd>{snapshot.regular_files}</dd></div>
        <div><dt>Pastas</dt><dd>{snapshot.directories}</dd></div>
        <div><dt>Links</dt><dd>{snapshot.symlinks}</dd></div>
        <div><dt>Erros</dt><dd>{snapshot.errors}</dd></div>
        <div><dt>Truncado</dt><dd>{snapshot.truncated ? "sim" : "não"}</dd></div>
      </dl>
      {#if snapshot.error_samples.length > 0}
        <ul class="ws-errors" aria-label="Amostra de erros da varredura">
          {#each snapshot.error_samples as sample}
            <li>{sample}</li>
          {/each}
        </ul>
      {/if}
    {/if}

    {#if results}
      <h3>Resultados ({results.matched})</h3>
      <div class="ws-table-wrap">
        <table>
          <caption>
            Arquivos e pastas que casam com os filtros; {results.returned} de {results.matched}
            exibidos.
          </caption>
          <thead>
            <tr><th scope="col">Caminho relativo</th><th scope="col">Tipo</th><th scope="col">Tamanho</th><th scope="col">Modificado</th><th scope="col">Links</th></tr>
          </thead>
          <tbody>
            {#each results.entries as entry}
              <tr>
                <th scope="row">{showPath(entry.path)}</th>
                <td>{entry.kind}</td>
                <td>{formatSize(entry.size)}</td>
                <td>{formatDate(entry.modified_ns)}</td>
                <td>{entry.nlink}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}

    {#if inventory}
      <h3>Inventário de armazenamento</h3>
      <dl class="ws-stats" aria-label="Inventário de armazenamento">
        <div><dt>Arquivos</dt><dd>{inventory.inventory.regular_files}</dd></div>
        <div><dt>Bytes aparentes</dt><dd>{formatSize(inventory.inventory.apparent_bytes)}</dd></div>
        <div><dt>Bytes únicos</dt><dd>{formatSize(inventory.inventory.unique_bytes)}</dd></div>
        <div><dt>Economia por hardlink</dt><dd>{formatSize(inventory.inventory.hardlink_savings)}</dd></div>
        <div><dt>Extensões</dt><dd>{Object.keys(inventory.inventory.by_extension).length}</dd></div>
      </dl>
    {/if}

    {#if duplicates}
      <h3>Possíveis duplicatas</h3>
      <p>
        {duplicates.report.groups.length} grupo(s) · {duplicates.report.hashed_files} arquivo(s) hasheados ·
        recuperação potencial {formatSize(duplicates.report.potential_reclaim_bytes)} (estimativa; nada é apagado).
      </p>
      {#if duplicates.report.errors.length > 0}
        <p class="banner" role="note">
          {duplicates.report.errors.length} arquivo(s) não puderam ser hasheados; os grupos
          correspondentes aparecem como “mesmo tamanho, sem confirmação”.
        </p>
      {/if}
      <ul>
        {#each duplicates.report.groups as group}
          <li>
            <strong>{group.confidence === "exact_content" ? "Conteúdo idêntico" : "Mesmo tamanho (não confirmado)"}</strong>
            · {formatSize(group.size)} · {group.paths.length} caminho(s)
            <ul>
              {#each group.paths as path}
                <li>{showPath(path)}</li>
              {/each}
            </ul>
          </li>
        {/each}
      </ul>
    {/if}

    <div class="ws-row">
      <label for="ws-dest">Prévia de movimentação para (pasta relativa)</label>
      <input id="ws-dest" bind:value={destDir} placeholder="ex.: organizados/2026" />
      <button
        type="button"
        onclick={previewPlan}
        disabled={busy || rootId === null || !results}
      >
        Gerar prévia
      </button>
    </div>

    {#if plan}
      <h3>Prévia do plano</h3>
      {#if plan.rejected.length > 0}
        <ul class="ws-errors" aria-label="Nomes rejeitados na prévia">
          {#each plan.rejected as rejection}
            <li>{rejection}</li>
          {/each}
        </ul>
      {/if}
      <!-- Região rolável precisa ser focável por teclado (WCAG 2.2); o papel é apenas informativo. -->
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <pre class="ws-preview" tabindex="0" aria-label="Relatório da prévia do plano">{plan.markdown}</pre>
    {/if}
  {/if}

  <p class="ws-status" role="status" aria-live="polite">{status}</p>
  {#if error}
    <p class="ws-error" role="alert">{error}</p>
  {/if}
</section>

<style>
  .workspace {
    margin-top: 1rem;
  }
  .ws-row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: center;
    margin-block: 0.6rem;
  }
  .ws-row label {
    font-weight: 600;
  }
  .ws-row input,
  .ws-row select {
    min-width: 8rem;
    padding: 0.25rem 0.4rem;
  }
  .ws-stats {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem 1.5rem;
    margin: 0.5rem 0;
  }
  .ws-stats div {
    display: flex;
    gap: 0.4rem;
  }
  .ws-stats dt {
    font-weight: 600;
  }
  .ws-stats dd {
    margin: 0;
  }
  .ws-table-wrap {
    overflow-x: auto;
    max-height: 18rem;
  }
  .ws-errors {
    color: var(--danger, #a00);
  }
  .ws-preview {
    max-height: 20rem;
    overflow: auto;
    white-space: pre-wrap;
  }
  .ws-status {
    margin-top: 0.5rem;
  }
  .ws-error {
    color: var(--danger, #a00);
    font-weight: 600;
  }
</style>
