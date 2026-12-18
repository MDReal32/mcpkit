<script lang="ts">
  import type { TokenPage } from "./token-page";
  import { tokenPageUrl } from "./token-page-url";

  interface Props {
    host: string;
    pages: TokenPage[];
  }

  const { host, pages }: Props = $props();
</script>

<div class="flex flex-wrap gap-x-5 gap-y-1">
  {#each pages as page (page.path)}
    {@const url = tokenPageUrl(host, page.path)}
    {#if url}
      <span class="group relative">
        <a class="text-secondary underline" href={url} target="_blank" rel="noopener noreferrer">{page.title} ↗</a>
        {#if page.tip}
          <span
            role="tooltip"
            class="pointer-events-none invisible absolute top-full left-0 z-10 mt-1 w-80 rounded-lg border border-line bg-page px-3 py-2 text-sm text-muted group-focus-within:visible group-hover:visible"
          >
            {page.tip}
          </span>
        {/if}
      </span>
    {/if}
  {/each}
</div>
