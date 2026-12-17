<script lang="ts">
  import AddSiteForm from "./self-hosted/AddSiteForm.svelte";
  import { addSite } from "./self-hosted/api/add-site";
  import { removeSite } from "./self-hosted/api/remove-site";
  import { replaceToken } from "./self-hosted/api/replace-token";
  import { CLOUD_TAB, NEW_TAB } from "./self-hosted/const";
  import DeleteDialog from "./self-hosted/delete/DeleteDialog.svelte";
  import type { HostForm } from "./self-hosted/host-form";
  import SiteDetails from "./self-hosted/SiteDetails.svelte";
  import { siteTab } from "./self-hosted/site-tab";
  import PanelTabs from "./self-hosted/tabs/PanelTabs.svelte";
  import type { Server } from "./server";
  import StateBadge from "./state/StateBadge.svelte";

  interface Props {
    server: Server;
    onconnect: (server: Server) => void;
    onchange: () => Promise<void>;
    onerror: (error: unknown) => void;
  }

  const { server, onconnect, onchange, onerror }: Props = $props();
  const connected = $derived(server.state === "connected");

  let active = $state(CLOUD_TAB);
  let adding = $state(false);
  let deleting = $state<string | null>(null);

  const onCloud = $derived(!server.selfHosted || active === CLOUD_TAB);
  const activeSite = $derived(server.selfHosted?.sites.find((site) => siteTab(site.name) === active));

  const startAdding = () => {
    adding = true;
    active = NEW_TAB;
  };

  const cancelAdding = () => {
    adding = false;
    active = CLOUD_TAB;
  };

  const add = async (name: string, products: Record<string, HostForm>) => {
    try {
      await addSite(server.name, name, products);
      await onchange();
      adding = false;
      active = siteTab(name);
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
      active = CLOUD_TAB;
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
      onpick={(tab) => (active = tab)}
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
    <AddSiteForm server={server.name} products={server.selfHosted.products} onadd={add} />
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
