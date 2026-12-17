<script lang="ts">
  import { onMount } from "svelte";

  import { fetchServers, startConnection } from "./lib/api";
  import { hashOf, pickServer, selectServer } from "./lib/selected-server";
  import type { Server } from "./lib/server";
  import ServerList from "./ServerList.svelte";
  import ServerPanel from "./ServerPanel.svelte";

  let servers = $state<Server[]>([]);
  let notice = $state<string | null>(null);
  let hash = $state(hashOf());

  const selected = $derived(pickServer(servers, hash));

  const showError = (error: unknown) => {
    notice = error instanceof Error ? error.message : String(error);
  };

  const connect = async (server: Server) => {
    try {
      window.location.assign(await startConnection(server.name));
    } catch (error) {
      showError(error);
    }
  };

  const select = (server: Server) => {
    selectServer(server.name);
  };

  onMount(async () => {
    const failure = new URLSearchParams(window.location.search).get("error");
    if (failure) {
      notice = failure;
      window.history.replaceState(null, "", `/${window.location.hash}`);
    }
    try {
      servers = await fetchServers();
    } catch (error) {
      showError(error);
    }
  });
</script>

<svelte:window onhashchange={() => (hash = hashOf())} />

<div class="md:flex">
  <ServerList {servers} {selected} onselect={select} />
  <main class="min-h-screen min-w-0 flex-1">
    {#if notice}
      <p class="m-8 mb-0 rounded-lg border border-fail px-4 py-3 text-fail" role="alert">{notice}</p>
    {/if}
    {#if selected}
      {#key selected.name}
        <ServerPanel server={selected} onconnect={connect} />
      {/key}
    {/if}
  </main>
</div>
