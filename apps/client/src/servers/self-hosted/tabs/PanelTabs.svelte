<script lang="ts">
  import { CLOUD_TAB, NEW_TAB } from "../const";
  import type { SelfHostedSite } from "../self-hosted-site";
  import { siteTab } from "../site-tab";
  import TabButton from "./TabButton.svelte";

  interface Props {
    sites: SelfHostedSite[];
    adding: boolean;
    active: string;
    onpick: (tab: string) => void;
    onadd: () => void;
    oncancel: () => void;
    ondelete: (site: string) => void;
  }

  const { sites, adding, active, onpick, onadd, oncancel, ondelete }: Props = $props();
</script>

<nav class="flex flex-wrap items-end gap-1 border-b border-line px-8">
  <TabButton active={active === CLOUD_TAB} onpick={() => onpick(CLOUD_TAB)}>Cloud</TabButton>
  {#each sites as site (site.name)}
    <TabButton
      active={active === siteTab(site.name)}
      onpick={() => onpick(siteTab(site.name))}
      onclose={() => ondelete(site.name)}
      closeLabel="Delete {site.name}"
    >
      {site.name}
    </TabButton>
  {/each}
  {#if adding}
    <TabButton active={active === NEW_TAB} onpick={() => onpick(NEW_TAB)} onclose={oncancel} closeLabel="Close">New</TabButton>
  {/if}
  <button type="button" class="cursor-pointer px-3 py-2 text-lg leading-none text-muted hover:text-content" aria-label="Add" title="Add" onclick={onadd}>
    +
  </button>
</nav>
