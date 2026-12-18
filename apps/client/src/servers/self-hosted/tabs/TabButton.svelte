<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    active: boolean;
    onpick: () => void;
    onclose?: () => void;
    closeLabel?: string;
    children: Snippet;
  }

  const { active, onpick, onclose, closeLabel, children }: Props = $props();
</script>

<div class="flex items-center border-b-2 {active ? 'border-primary text-content' : 'border-transparent text-muted hover:text-content'}">
  <button type="button" class="cursor-pointer px-3 py-2 {active ? 'font-semibold' : ''}" aria-current={active ? "page" : undefined} onclick={onpick}>
    {@render children()}
  </button>
  {#if onclose}
    <button type="button" class="cursor-pointer rounded px-1 text-muted hover:text-fail" aria-label={closeLabel} title={closeLabel} onclick={onclose}>
      ×
    </button>
  {/if}
</div>
