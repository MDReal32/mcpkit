<script lang="ts">
  import { onMount } from "svelte";

  import { fetchServers } from "./servers/api/fetch-servers";
  import { startConnection } from "./servers/api/start-connection";
  import { pickServer } from "./servers/selection/pick-server";
  import { routeOf } from "./servers/selection/route-of";
  import { selectServer } from "./servers/selection/select-server";
  import type { Server } from "./servers/server";
  import ServerList from "./servers/ServerList.svelte";
  import ServerPanel from "./servers/ServerPanel.svelte";

  let servers = $state<Server[]>([]);
  let notice = $state<string | null>(null);
  let route = $state(routeOf());

  const selected = $derived(pickServer(servers, route.server));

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

  const reload = async () => {
    servers = await fetchServers();
    notice = null;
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

<svelte:window onhashchange={() => (route = routeOf())} />

<div class="md:flex">
  <ServerList {servers} {selected} onselect={select} />
  <main class="min-h-screen min-w-0 flex-1">
    {#if notice}
      <p class="m-8 mb-0 rounded-lg border border-fail px-4 py-3 text-fail" role="alert">{notice}</p>
    {/if}
    {#if selected}
      {#key selected.name}
        <ServerPanel server={selected} site={route.site} prefill={route.prefill} onconnect={connect} onchange={reload} onerror={showError} />
      {/key}
    {/if}
  </main>
</div>
