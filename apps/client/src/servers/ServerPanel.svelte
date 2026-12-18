<script lang="ts">
  import AddSiteForm from "./self-hosted/AddSiteForm.svelte";
  import { addSite } from "./self-hosted/api/add-site";
  import { removeSite } from "./self-hosted/api/remove-site";
  import { replaceToken } from "./self-hosted/api/replace-token";
  import { CLOUD_TAB, NEW_TAB } from "./self-hosted/const";
  import DeleteDialog from "./self-hosted/delete/DeleteDialog.svelte";
  import type { HostForm } from "./self-hosted/host-form";
  import type { SitePrefill } from "./self-hosted/site-prefill";
  import SiteDetails from "./self-hosted/SiteDetails.svelte";
  import { siteTab } from "./self-hosted/site-tab";
  import PanelTabs from "./self-hosted/tabs/PanelTabs.svelte";
  import { selectServer } from "./selection/select-server";
  import type { Server } from "./server";
  import StateBadge from "./state/StateBadge.svelte";

  interface Props {
    server: Server;
    site: string | null;
    prefill: SitePrefill | null;
    onconnect: (server: Server) => void;
    onchange: () => Promise<void>;
    onerror: (error: unknown) => void;
  }

  const { server, site, prefill, onconnect, onchange, onerror }: Props = $props();
  const connected = $derived(server.state === "connected");

  let adding = $state(false);
  let showingNew = $state(false);
  let deleting = $state<string | null>(null);

  const activeSite = $derived(server.selfHosted?.sites.find((entry) => entry.name === site));
  const active = $derived(showingNew ? NEW_TAB : activeSite ? siteTab(activeSite.name) : CLOUD_TAB);
  const onCloud = $derived(!server.selfHosted || active === CLOUD_TAB);

  const openSite = (name: string | null) => {
    showingNew = false;
    selectServer(server.name, name);
  };

  $effect(() => {
    if (prefill && server.selfHosted) {
      adding = true;
      showingNew = true;
    }
  });

  const startAdding = () => {
    adding = true;
    showingNew = true;
  };

  const cancelAdding = () => {
    adding = false;
    openSite(null);
  };

  const add = async (name: string, products: Record<string, HostForm>) => {
    try {
      await addSite(server.name, name, products, prefill?.session ?? null);
      await onchange();
      adding = false;
      openSite(name);
      return true;
    } catch (error) {
      onerror(error);
      return false;
    }
  };

  const replace = async (product: string, token: string) => {
    if (!activeSite) {
      return false;
    }
    try {
      await replaceToken(server.name, activeSite.name, product, token);
      await onchange();
      return true;
    } catch (error) {
      onerror(error);
      return false;
    }
  };

  const remove = async (name: string) => {
    deleting = null;
    try {
      await removeSite(server.name, name);
      openSite(null);
      await onchange();
    } catch (error) {
      onerror(error);
    }
  };
</script>

<section>
  <header class="flex items-center justify-between gap-4 border-b border-line px-8 py-5">
    <h1 class="text-xl font-semibold">{server.title}</h1>
    {#if onCloud}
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
    {/if}
  </header>
  {#if server.selfHosted}
    <PanelTabs
      sites={server.selfHosted.sites}
      {adding}
      {active}
      onpick={openSite}
      onpicknew={() => (showingNew = true)}
      onadd={startAdding}
      oncancel={cancelAdding}
      ondelete={(name) => (deleting = name)}
    />
  {/if}
  {#if onCloud}
  <dl class="grid grid-cols-[8rem_1fr] gap-y-3 px-8 py-6">
    <dt class="text-muted">Section</dt>
    <dd>{server.section}</dd>
    <dt class="text-muted">Auth</dt>
    <dd>{server.auth}</dd>
    <dt class="text-muted">State</dt>
    <dd><StateBadge state={server.state} /></dd>
  </dl>
  {:else if active === NEW_TAB && server.selfHosted}
    {#key prefill}
      <AddSiteForm server={server.name} products={server.selfHosted.products} {prefill} onadd={add} />
    {/key}
  {:else if activeSite && server.selfHosted}
    {#key activeSite.name}
      <SiteDetails site={activeSite} products={server.selfHosted.products} onreplace={replace} />
    {/key}
  {/if}
  {#if deleting}
    {@const name = deleting}
    <DeleteDialog {name} ondelete={() => remove(name)} oncancel={() => (deleting = null)} />
  {/if}
</section>
