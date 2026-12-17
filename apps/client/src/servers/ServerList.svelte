<script lang="ts">
  import type { Server } from "./server";
  import ServerListItem from "./ServerListItem.svelte";
  import ThemeToggle from "../theme/ThemeToggle.svelte";

  interface Props {
    servers: Server[];
    selected: Server | undefined;
    onselect: (server: Server) => void;
  }

  const { servers, selected, onselect }: Props = $props();
</script>

<aside class="flex flex-col border-b border-line bg-surface md:min-h-screen md:w-64 md:border-r md:border-b-0">
  <div class="flex items-center justify-between px-4 py-4">
    <span class="text-lg font-semibold">UseMCPKit</span>
    <ThemeToggle />
  </div>
  <nav class="flex flex-col gap-1 px-2 pb-4">
    {#each servers as server (server.name)}
      <ServerListItem {server} selected={server.name === selected?.name} {onselect} />
    {/each}
  </nav>
</aside>
