<script lang="ts">
  import type { Entry } from "./data";

  type Props = {
    entry: Entry | undefined;
    open: boolean;
    onclose: (message: string) => void;
  };

  let { entry, open = $bindable(), onclose }: Props = $props();
  let dialogEl = $state<HTMLDialogElement | null>(null);
  let choice = $state("skip");

  $effect(() => {
    if (!dialogEl) return;
    if (open && !dialogEl.open) dialogEl.showModal();
    else if (!open && dialogEl.open) dialogEl.close();
  });

  function finish(message: string) {
    open = false;
    onclose(message);
  }

  function nativeClose() {
    if (open) {
      open = false;
      onclose("fechado com Escape");
    }
  }
</script>

<dialog bind:this={dialogEl} aria-labelledby="conflict-title" aria-describedby="conflict-desc" onclose={nativeClose}>
  <h2 id="conflict-title">Resolver conflito de destino</h2>
  <p id="conflict-desc">
    O destino de <strong>{entry?.name ?? "item"}</strong> já existe. Nada foi alterado até aqui.
  </p>
  <fieldset class="conflict">
    <legend>Como proceder?</legend>
    <label><input type="radio" name="resolucao" value="skip" bind:group={choice} /> Pular este arquivo</label>
    <label><input type="radio" name="resolucao" value="both" bind:group={choice} /> Manter ambos (sufixo numérico)</label>
    <label><input type="radio" name="resolucao" value="other" bind:group={choice} /> Escolher outro destino</label>
  </fieldset>
  <p class="banner">Substituir o arquivo existente não é oferecido no MVP.</p>
  <div class="dialog-actions">
    <button type="button" onclick={() => finish("cancelado")}>Cancelar</button>
    <button type="button" onclick={() => finish(`resolução: ${choice}`)}>Confirmar</button>
  </div>
</dialog>
