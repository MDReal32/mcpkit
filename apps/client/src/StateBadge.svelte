<script lang="ts">
  import type { ServerState } from "./lib/server-state";
  import { STATE_TONES } from "./lib/state-tone";

  interface Props {
    state: ServerState;
    dotOnly?: boolean;
  }

  const { state, dotOnly = false }: Props = $props();
  const tone = $derived(STATE_TONES[state]);
</script>

<span class="inline-flex items-center gap-2 {tone.text}">
  <span class="size-2 shrink-0 rounded-full {tone.dot}"></span>
  {#if !dotOnly}
    {state}
  {/if}
</span>
