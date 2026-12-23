<script lang="ts">
  import ConflictDialog from "./lib/ConflictDialog.svelte";
  import FileTable from "./lib/FileTable.svelte";
  import FolderTree from "./lib/FolderTree.svelte";
  import Inspector from "./lib/Inspector.svelte";
  import VirtualList from "./lib/VirtualList.svelte";
  import WorkspacePanel from "./lib/WorkspacePanel.svelte";
  import { entries, type Entry } from "./lib/data";

  let theme = $state("auto");
  let fontScale = $state(1);
  let reduceMotion = $state(false);
  let selected = $state(new Set<number>([1, 2, 4, 5]));
  let focusedEntry = $state<Entry | undefined>(entries[0]);
  let conflictEntry = $state<Entry | undefined>(undefined);
  let conflictOpen = $state(false);
  let status = $state("Pronto. Nada foi alterado.");
  let confirmEl = $state<HTMLDialogElement | null>(null);

  $effect(() => {
    const mq = window.matchMedia("(prefers-color-scheme: light)");
    const apply = () => {
      const effective = theme === "auto" ? (mq.matches ? "light" : "dark") : theme;
      document.documentElement.dataset.theme = effective;
    };
    apply();
    if (theme === "auto") {
      mq.addEventListener("change", apply);
      return () => mq.removeEventListener("change", apply);
    }
    return undefined;
  });

  $effect(() => {
    document.documentElement.style.setProperty("--font-scale", String(fontScale));
  });

  $effect(() => {
    document.documentElement.dataset.motion = reduceMotion ? "reduce" : "auto";
  });

  function openConflict(entry?: Entry) {
    const target = entry ?? entries.find((candidate) => candidate.status === "conflict");
    if (!target) {
      status = "Nenhum conflito no plano fictício.";
      return;
    }
    conflictEntry = target;
    conflictOpen = true;
  }

  let conflicts = $derived(entries.filter((entry) => entry.status === "conflict").length);
</script>

<a class="skip-link" href="#main">Pular para o conteúdo</a>

<header class="top">
  <h1>FilePilot <span>· spike de acessibilidade M0</span></h1>
  <div class="toolbar" role="group" aria-label="Aparência e acessibilidade">
    <fieldset>
      <legend>Tema</legend>
      {#each [["auto", "Automático"], ["light", "Claro"], ["dark", "Escuro"], ["contrast", "Alto contraste"]] as [value, label]}
        <label><input type="radio" name="tema" {value} bind:group={theme} /> {label}</label>
      {/each}
    </fieldset>
    <fieldset>
      <legend>Texto</legend>
      {#each [1, 1.5, 2] as scale}
        <button type="button" aria-pressed={fontScale === scale} onclick={() => (fontScale = scale)}>
          {scale * 100}%
        </button>
      {/each}
    </fieldset>
    <label><input type="checkbox" bind:checked={reduceMotion} /> Reduzir movimento</label>
  </div>
</header>

<div class="layout">
  <nav class="panel" aria-label="Navegação de pastas">
    <h2>Pastas</h2>
    <FolderTree />
  </nav>

  <main id="main" class="panel">
    <h2 id="plan-title">Prévia do plano <span class="count">{selected.size} selecionados</span></h2>
    <p class="banner" role="note">Nada foi alterado. Dados fictícios, prévia somente leitura.</p>
    <div class="toolbar" style="margin-bottom:.6rem">
      <button type="button" onclick={() => openConflict()}>Resolver conflito ({conflicts})</button>
      <button type="button" onclick={() => confirmEl?.showModal()}>Executar selecionados…</button>
      <span class="count">Enter abre conflito na linha focada</span>
    </div>
    <FileTable
      {selected}
      onselectionchange={(next) => {
        selected = next;
        status = `${next.size} item(ns) selecionado(s).`;
      }}
      onfocusentry={(entry) => (focusedEntry = entry)}
      onopenconflict={(entry) => openConflict(entry)}
    />
    <h2 style="margin-top:1rem">Lista longa virtualizada</h2>
    <VirtualList />
    <WorkspacePanel />
  </main>

  <Inspector entry={focusedEntry} />
</div>

<footer class="statusbar">
  <span>{status}</span>
  <span>Raiz fictícia · somente leitura</span>
  <span>WebView: WebKitGTK (Tauri)</span>
</footer>

<div class="sr-only" role="status" aria-live="polite">{status}</div>

<ConflictDialog
  entry={conflictEntry}
  bind:open={conflictOpen}
  onclose={(message) => (status = `Conflito: ${message}. Nada foi alterado.`)}
/>

<dialog bind:this={confirmEl} aria-labelledby="confirm-title" aria-describedby="confirm-desc">
  <h2 id="confirm-title">Confirmar execução</h2>
  <p id="confirm-desc">{selected.size} item(ns) seriam movidos segundo o plano revisado.</p>
  <ul>
    <li>Nenhum arquivo existente será sobrescrito.</li>
    <li>Cada item será registrado no journal.</li>
    <li>Você poderá desfazer somente o que for verificável.</li>
  </ul>
  <p class="banner">Simulação do spike: nenhum arquivo real será movido.</p>
  <div class="dialog-actions">
    <button type="button" onclick={() => confirmEl?.close()}>Cancelar</button>
    <button
      type="button"
      onclick={() => {
        confirmEl?.close();
        status = `Execução simulada de ${selected.size} item(ns). Nada foi movido.`;
      }}>Executar (simulado)</button
    >
  </div>
</dialog>
