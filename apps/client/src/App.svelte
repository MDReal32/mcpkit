<script lang="ts">
  import { onMount } from "svelte";

  import { fetchServers, startConnection } from "./lib/api";
  import type { Server } from "./lib/server";
  import ServerRow from "./ServerRow.svelte";

  let servers = $state<Server[]>([]);
  let notice = $state<string | null>(null);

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

  onMount(async () => {
    const failure = new URLSearchParams(window.location.search).get("error");
    if (failure) {
      notice = failure;
      window.history.replaceState(null, "", "/");
    }
    try {
      servers = await fetchServers();
    } catch (error) {
      showError(error);
    }
  });
</script>

<main>
  <h1>Permissions</h1>
  {#if notice}
    <p class="notice" role="alert">{notice}</p>
  {/if}
  <table>
    <thead>
      <tr>
        <th>Server</th>
        <th>Section</th>
        <th>Auth</th>
        <th>State</th>
        <th></th>
      </tr>
    </thead>
    <tbody>
      {#each servers as server (server.name)}
        <ServerRow {server} onconnect={connect} />
      {/each}
    </tbody>
  </table>
</main>
