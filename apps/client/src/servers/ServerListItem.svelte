<script lang="ts">
  import type { Server } from "./server";
  import StateBadge from "./state/StateBadge.svelte";

  interface Props {
    server: Server;
    selected: boolean;
    onselect: (server: Server) => void;
  }

  const { server, selected, onselect }: Props = $props();
</script>

<button
  type="button"
  class="flex w-full cursor-pointer items-center justify-between gap-3 rounded-lg px-3 py-2 text-left {selected
    ? 'bg-page font-semibold'
    : 'hover:bg-page'}"
  aria-current={selected ? "page" : undefined}
  onclick={() => onselect(server)}
>
  <span class="truncate">{server.title}</span>
  <StateBadge state={server.state} dotOnly />
</button>
