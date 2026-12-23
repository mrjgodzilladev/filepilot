<script lang="ts">
  import { tree, type TreeNode } from "./data";

  type FlatNode = {
    id: string;
    name: string;
    depth: number;
    hasChildren: boolean;
    expanded: boolean;
    parentId: string | null;
  };

  let expanded = $state<Set<string>>(new Set(["Raízes autorizadas", "Downloads", "Documentos", "Projetos"]));
  let selected = $state("Downloads");
  let focused = $state(1);
  let rows = $derived(flatten(tree));

  function flatten(node: TreeNode, depth = 0, parentId: string | null = null): FlatNode[] {
    const id = parentId ? `${parentId}/${node.name}` : node.name;
    const hasChildren = !!node.children?.length;
    const isExpanded = expanded.has(id);
    const self: FlatNode = { id, name: node.name, depth, hasChildren, expanded: isExpanded, parentId };
    const children = hasChildren && isExpanded ? node.children!.flatMap((child) => flatten(child, depth + 1, id)) : [];
    return [self, ...children];
  }

  function toggle(id: string) {
    const next = new Set(expanded);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    expanded = next;
  }

  function moveFocus(index: number) {
    if (index < 0 || index >= rows.length) return;
    focused = index;
    document.getElementById(`tree-item-${index}`)?.focus();
  }

  function onkeydown(event: KeyboardEvent) {
    const row = rows[focused];
    if (!row) return;
    if (event.key === "ArrowDown") {
      event.preventDefault();
      moveFocus(Math.min(rows.length - 1, focused + 1));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      moveFocus(Math.max(0, focused - 1));
    } else if (event.key === "ArrowRight") {
      event.preventDefault();
      if (row.hasChildren && !row.expanded) toggle(row.id);
      else if (row.hasChildren) moveFocus(Math.min(rows.length - 1, focused + 1));
    } else if (event.key === "ArrowLeft") {
      event.preventDefault();
      if (row.hasChildren && row.expanded) toggle(row.id);
      else if (row.parentId) moveFocus(rows.findIndex((r) => r.id === row.parentId));
    } else if (event.key === "Home") {
      event.preventDefault();
      moveFocus(0);
    } else if (event.key === "End") {
      event.preventDefault();
      moveFocus(rows.length - 1);
    } else if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      selected = row.id;
    }
  }
</script>

<ul class="tree" role="tree" aria-label="Pastas autorizadas">
  {#each rows as row, index (row.id)}
    <li
      id={`tree-item-${index}`}
      role="treeitem"
      aria-level={row.depth + 1}
      aria-expanded={row.hasChildren ? row.expanded : undefined}
      aria-selected={selected === row.id}
      tabindex={index === focused ? 0 : -1}
      class="tree-item"
      onclick={() => {
        selected = row.id;
        focused = index;
        if (row.hasChildren) toggle(row.id);
      }}
      onfocus={() => (focused = index)}
      onkeydown={onkeydown}
    >
      <span class="twisty" aria-hidden="true">{row.hasChildren ? "▸" : "·"}</span>
      <span>{row.name}</span>
    </li>
  {/each}
</ul>
