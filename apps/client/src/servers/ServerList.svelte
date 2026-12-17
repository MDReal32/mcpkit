<script lang="ts">
  import ThemeToggle from "../theme/ThemeToggle.svelte";
  import { buildFolders } from "./folders/build-folders";
  import { sectionPaths } from "./folders/section-paths";
  import ServerFolder from "./folders/ServerFolder.svelte";
  import { storeOpenFolders } from "./folders/store-open-folders";
  import { storedOpenFolders } from "./folders/stored-open-folders";
  import { togglePath } from "./folders/toggle-path";
  import { matchesSearch } from "./search/matches-search";
  import ServerSearch from "./search/ServerSearch.svelte";
  import type { Server } from "./server";

  interface Props {
    servers: Server[];
    selected: Server | undefined;
    onselect: (server: Server) => void;
  }

  const { servers, selected, onselect }: Props = $props();

  let search = $state("");
  let toggled = $state<ReadonlySet<string> | null>(storedOpenFolders());
  let toggledInSearch = $state<ReadonlySet<string> | null>(null);

  const searching = $derived(search.trim() !== "");
  const found = $derived(searching ? servers.filter((server) => matchesSearch(server, search)) : servers);
  const folders = $derived(buildFolders(found));
  const open = $derived(
    searching
      ? (toggledInSearch ?? new Set(found.flatMap((server) => sectionPaths(server.section))))
      : (toggled ?? new Set(selected ? sectionPaths(selected.section) : []))
  );

  const changeSearch = (value: string) => {
    search = value;
    toggledInSearch = null;
  };

  const toggle = (path: string) => {
    if (searching) {
      toggledInSearch = togglePath(open, path);
      return;
    }
    toggled = togglePath(open, path);
    storeOpenFolders(toggled);
  };
</script>

<aside class="flex flex-col border-b border-line bg-surface md:min-h-screen md:w-64 md:border-r md:border-b-0">
  <div class="flex items-center justify-between px-4 py-4">
    <span class="text-lg font-semibold">UseMCPKit</span>
    <ThemeToggle />
  </div>
  <ServerSearch value={search} onsearch={changeSearch} />
  <nav class="flex flex-col gap-1 px-2 pb-4">
    {#each folders as folder (folder.path)}
      <ServerFolder {folder} {open} {selected} ontoggle={toggle} {onselect} />
    {/each}
    {#if searching && found.length === 0}
      <p class="px-2 py-1.5 text-muted">No servers found</p>
    {/if}
  </nav>
</aside>
