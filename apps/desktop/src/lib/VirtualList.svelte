<script lang="ts">
  import { longList } from "./data";

  const rowHeight = 36;
  const viewport = 260;
  let scroller = $state<HTMLDivElement | null>(null);
  let focused = $state(0);
  let scrollTop = $state(0);
  let start = $derived(Math.max(0, Math.floor(scrollTop / rowHeight) - 2));
  let visible = $derived(longList.slice(start, Math.min(longList.length, start + Math.ceil(viewport / rowHeight) + 5)));

  $effect(() => {
    if (!scroller) return;
    const top = focused * rowHeight;
    if (top < scroller.scrollTop) scroller.scrollTop = top;
    else if (top + rowHeight > scroller.scrollTop + viewport) scroller.scrollTop = top + rowHeight - viewport;
  });

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      focused = Math.min(longList.length - 1, focused + 1);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      focused = Math.max(0, focused - 1);
    } else if (event.key === "Home") {
      event.preventDefault();
      focused = 0;
    } else if (event.key === "End") {
      event.preventDefault();
      focused = longList.length - 1;
    } else if (event.key === "PageDown") {
      event.preventDefault();
      focused = Math.min(longList.length - 1, focused + 8);
    } else if (event.key === "PageUp") {
      event.preventDefault();
      focused = Math.max(0, focused - 8);
    }
  }
</script>

<div
  class="listbox"
  role="listbox"
  aria-label="Lista longa virtualizada com 5.000 itens fictícios"
  aria-activedescendant={`vl-${focused}`}
  tabindex="0"
  bind:this={scroller}
  onscroll={(event) => (scrollTop = (event.currentTarget as HTMLDivElement).scrollTop)}
  onkeydown={onkeydown}
>
  <div style={`height:${start * rowHeight}px`} aria-hidden="true"></div>
  {#each visible as item, index (start + index)}
    <div
      id={`vl-${start + index}`}
      class="row"
      role="option"
      aria-selected={start + index === focused}
      aria-posinset={start + index + 1}
      aria-setsize={longList.length}
    >
      {item}
    </div>
  {/each}
  <div style={`height:${(longList.length - start - visible.length) * rowHeight}px`} aria-hidden="true"></div>
</div>
<p class="sr-only" aria-live="polite">Item {focused + 1} de {longList.length}: {longList[focused]}</p>
