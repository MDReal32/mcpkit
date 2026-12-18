<script lang="ts">
  import { chooseTheme } from "./choose-theme";
  import { currentTheme } from "./current-theme";
  import type { Theme } from "./theme";

  let theme = $state<Theme>(currentTheme());

  const next = $derived<Theme>(theme === "dark" ? "light" : "dark");

  const toggle = () => {
    chooseTheme(next);
    theme = next;
  };
</script>

<button
  type="button"
  class="cursor-pointer rounded-lg border border-line bg-surface p-2 text-content"
  aria-label="Switch to the {next} theme"
  title="Switch to the {next} theme"
  onclick={toggle}
>
  <svg viewBox="0 0 24 24" class="size-5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    {#if theme === "dark"}
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
    {:else}
      <path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z" />
    {/if}
  </svg>
</button>
