<script lang="ts">
  import { formatSize, type Entry } from "./data";

  type Props = { entry: Entry | undefined };
  let { entry }: Props = $props();
</script>

<aside class="panel inspector" aria-labelledby="inspector-title">
  <h2 id="inspector-title">Inspetor</h2>
  {#if entry}
    <dl>
      <dt>Nome</dt>
      <dd>{entry.name}</dd>
      <dt>Tipo</dt>
      <dd>{entry.kind === "file" ? "arquivo" : "diretório"}</dd>
      <dt>Tamanho</dt>
      <dd>{formatSize(entry.size)}</dd>
      <dt>Modificado</dt>
      <dd>{entry.modified}</dd>
      <dt>Situação</dt>
      <dd>{entry.status}</dd>
      <dt>Regra</dt>
      <dd>{entry.rule}</dd>
      <dt>Destino</dt>
      <dd>{entry.destination}</dd>
    </dl>
    <h3>Por que esta decisão</h3>
    <ul class="reasons">
      {#each entry.reasons as reason}
        <li>{reason}</li>
      {/each}
    </ul>
  {:else}
    <p>Nenhum item focado.</p>
  {/if}
</aside>
