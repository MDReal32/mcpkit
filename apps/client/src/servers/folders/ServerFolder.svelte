<script lang="ts">
  import type { Server } from "../server";
  import ServerListItem from "../ServerListItem.svelte";
  import type { Folder } from "./folder";
  import ServerFolder from "./ServerFolder.svelte";

  interface Props {
    folder: Folder;
    open: ReadonlySet<string>;
    selected: Server | undefined;
    ontoggle: (path: string) => void;
    onselect: (server: Server) => void;
  }

  const { folder, open, selected, ontoggle, onselect }: Props = $props();
  const expanded = $derived(open.has(folder.path));
</script>

<div class="flex flex-col gap-1">
  <button
    type="button"
    class="flex w-full cursor-pointer items-center gap-2 rounded-lg px-2 py-1.5 text-left text-muted hover:bg-page"
    aria-expanded={expanded}
    onclick={() => ontoggle(folder.path)}
  >
    <svg viewBox="0 0 24 24" class="size-4 shrink-0 transition-transform {expanded ? 'rotate-90' : ''}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="m9 18 6-6-6-6" />
    </svg>
    <svg viewBox="0 0 24 24" class="size-4 shrink-0" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" />
    </svg>
    <span class="truncate">{folder.name}</span>
  </button>
  {#if expanded}
    <div class="flex flex-col gap-1 pl-4">
      {#each folder.folders as child (child.path)}
        <ServerFolder folder={child} {open} {selected} {ontoggle} {onselect} />
      {/each}
      {#each folder.servers as server (server.name)}
        <ServerListItem {server} selected={server.name === selected?.name} {onselect} />
      {/each}
    </div>
  {/if}
</div>
