<script lang="ts">
  import { entries, formatSize, type Entry } from "./data";

  type Props = {
    selected: Set<number>;
    onselectionchange: (next: Set<number>) => void;
    onfocusentry: (entry: Entry) => void;
    onopenconflict: (entry: Entry) => void;
  };

  let { selected, onselectionchange, onfocusentry, onopenconflict }: Props = $props();
  let focused = $state(0);
  let lastClicked = $state<number | null>(null);

  function statusLabel(entry: Entry): string {
    switch (entry.status) {
      case "ok":
        return "✓ pronto";
      case "conflict":
        return "⚠ conflito";
      case "invalid":
        return "✕ inválido";
      case "duplicate":
        return "≡ duplicado";
    }
  }

  function applySelection(entry: Entry, index: number, event: MouseEvent) {
    if (event.shiftKey && lastClicked !== null) {
      const [from, to] = [Math.min(lastClicked, index), Math.max(lastClicked, index)];
      const next = new Set(selected);
      for (let i = from; i <= to; i++) next.add(entries[i].id);
      onselectionchange(next);
    } else if (event.ctrlKey || event.metaKey) {
      const next = new Set(selected);
      if (next.has(entry.id)) next.delete(entry.id);
      else next.add(entry.id);
      onselectionchange(next);
    } else {
      onselectionchange(new Set([entry.id]));
    }
    lastClicked = index;
    focused = index;
    onfocusentry(entry);
  }

  function onkeydown(event: KeyboardEvent, entry: Entry, index: number) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      const next = Math.min(entries.length - 1, index + 1);
      focused = next;
      onfocusentry(entries[next]);
      document.getElementById(`file-row-${entries[next].id}`)?.focus();
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      const next = Math.max(0, index - 1);
      focused = next;
      onfocusentry(entries[next]);
      document.getElementById(`file-row-${entries[next].id}`)?.focus();
    } else if (event.key === "Home") {
      event.preventDefault();
      focused = 0;
      onfocusentry(entries[0]);
      document.getElementById(`file-row-${entries[0].id}`)?.focus();
    } else if (event.key === "End") {
      event.preventDefault();
      const next = entries.length - 1;
      focused = next;
      onfocusentry(entries[next]);
      document.getElementById(`file-row-${entries[next].id}`)?.focus();
    } else if (event.key === " ") {
      event.preventDefault();
      const next = new Set(selected);
      if (next.has(entry.id)) next.delete(entry.id);
      else next.add(entry.id);
      onselectionchange(next);
    } else if (event.key === "Enter" && entry.status === "conflict") {
      event.preventDefault();
      onopenconflict(entry);
    }
  }

  let allSelected = $derived(entries.every((entry) => selected.has(entry.id)));
</script>

<div class="table-wrap">
<table class="files" aria-labelledby="plan-title">
  <caption>Plano fictício de organização · {entries.length} itens · {selected.size} selecionados</caption>
  <thead>
    <tr>
      <th scope="col">
        <input
          type="checkbox"
          aria-label="Selecionar todos os itens do plano"
          checked={allSelected}
          onchange={() => onselectionchange(allSelected ? new Set() : new Set(entries.map((entry) => entry.id)))}
        />
      </th>
      <th scope="col" aria-label="Nome">Nome</th>
      <th scope="col" aria-label="Tamanho">Tamanho</th>
      <th scope="col" aria-label="Modificado">Modificado</th>
      <th scope="col" aria-label="Situação">Situação</th>
      <th scope="col" aria-label="Regra">Regra</th>
      <th scope="col" aria-label="Destino">Destino</th>
    </tr>
  </thead>
  <tbody>
    {#each entries as entry, index (entry.id)}
      <tr
        id={`file-row-${entry.id}`}
        tabindex={index === focused ? 0 : -1}
        aria-selected={selected.has(entry.id)}
        onclick={(event) => applySelection(entry, index, event)}
        onfocus={() => {
          focused = index;
          onfocusentry(entry);
        }}
        onkeydown={(event) => onkeydown(event, entry, index)}
      >
        <td>
          <input
            type="checkbox"
            tabindex="-1"
            aria-label={`Selecionar ${entry.name}`}
            checked={selected.has(entry.id)}
            onchange={() => {
              const next = new Set(selected);
              if (next.has(entry.id)) next.delete(entry.id);
              else next.add(entry.id);
              onselectionchange(next);
            }}
          />
        </td>
        <td aria-label={`Nome: ${entry.name}`}>{entry.name}</td>
        <td aria-label={`Tamanho: ${formatSize(entry.size)}`}>{formatSize(entry.size)}</td>
        <td aria-label={`Modificado: ${entry.modified}`}>{entry.modified}</td>
        <td aria-label={`Situação: ${statusLabel(entry)}`}><span class={`status ${entry.status}`}>{statusLabel(entry)}</span></td>
        <td aria-label={`Regra: ${entry.rule}`}>{entry.rule}</td>
        <td aria-label={`Destino: ${entry.destination}`}>{entry.destination}</td>
      </tr>
    {/each}
  </tbody>
</table>
</div>
