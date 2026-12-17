<script lang="ts">
  import type { Server } from "./server";
  import StateBadge from "./state/StateBadge.svelte";

  interface Props {
    server: Server;
    onconnect: (server: Server) => void;
  }

  const { server, onconnect }: Props = $props();
  const connected = $derived(server.state === "connected");
</script>

<section>
  <header class="flex items-center justify-between gap-4 border-b border-line px-8 py-5">
    <h1 class="text-xl font-semibold">{server.title}</h1>
    <div class="flex items-center gap-4">
      {#if server.permissionsUrl}
        <a class="text-secondary underline" href={server.permissionsUrl} target="_blank" rel="noopener noreferrer">
          Permissions
        </a>
      {/if}
      <button
        type="button"
        class="cursor-pointer rounded-lg px-3.5 py-1.5 {connected
          ? 'border border-secondary text-secondary'
          : 'bg-primary text-on-primary'}"
        onclick={() => onconnect(server)}
      >
        {connected ? "Reconnect" : "Connect"}
      </button>
    </div>
  </header>
  <dl class="grid grid-cols-[8rem_1fr] gap-y-3 px-8 py-6">
    <dt class="text-muted">Section</dt>
    <dd>{server.section}</dd>
    <dt class="text-muted">Auth</dt>
    <dd>{server.auth}</dd>
    <dt class="text-muted">State</dt>
    <dd><StateBadge state={server.state} /></dd>
  </dl>
</section>
