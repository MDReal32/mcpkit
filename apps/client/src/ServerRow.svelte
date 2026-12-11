<script lang="ts">
  import type { Server } from "./lib/server";

  interface Props {
    server: Server;
    onconnect: (server: Server) => void;
  }

  const { server, onconnect }: Props = $props();
</script>

<tr>
  <td>{server.title}</td>
  <td>{server.section}</td>
  <td>{server.auth}</td>
  <td>{server.state}</td>
  <td>
    <button type="button" onclick={() => onconnect(server)}>
      {server.state === "connected" ? "Reconnect" : "Connect"}
    </button>
  </td>
</tr>
