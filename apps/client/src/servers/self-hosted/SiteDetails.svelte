<script lang="ts">
  import StateBadge from "../state/StateBadge.svelte";
  import type { SelfHostedProduct } from "./self-hosted-product";
  import type { SelfHostedSite } from "./self-hosted-site";
  import TokenLinks from "./TokenLinks.svelte";

  interface Props {
    site: SelfHostedSite;
    products: SelfHostedProduct[];
    onreplace: (product: string, token: string) => Promise<boolean>;
  }

  const { site, products, onreplace }: Props = $props();

  let tokens = $state<Record<string, string>>({});

  const titleOf = (product: string) => products.find((candidate) => candidate.name === product)?.title ?? product;

  const tokenPagesOf = (product: string) => products.find((candidate) => candidate.name === product)?.tokenPages ?? [];

  const replace = async (event: SubmitEvent, product: string) => {
    event.preventDefault();
    if (await onreplace(product, tokens[product] ?? "")) {
      tokens = { ...tokens, [product]: "" };
    }
  };
</script>

<div class="flex flex-col gap-8 px-8 py-6">
  {#each site.hosts as host (host.product)}
    <section class="flex max-w-xl flex-col gap-3">
      <dl class="grid grid-cols-[8rem_1fr] gap-y-3">
        <dt class="text-muted">Product</dt>
        <dd class="font-semibold">{titleOf(host.product)}</dd>
        <dt class="text-muted">Host</dt>
        <dd>{host.host}</dd>
        <dt class="text-muted">Version</dt>
        <dd>{host.version}</dd>
        <dt class="text-muted">Tools</dt>
        <dd>{host.tools}</dd>
        <dt class="text-muted">State</dt>
        <dd><StateBadge state={host.state} /></dd>
      </dl>
      <form class="grid grid-cols-[8rem_1fr] items-center" onsubmit={(event) => replace(event, host.product)}>
        <label class="text-muted" for="{site.name}-{host.product}-token">Token</label>
        <div class="flex gap-2">
          <input
            id="{site.name}-{host.product}-token"
            type="password"
            class="min-w-0 flex-1 rounded-lg border border-line bg-page px-3 py-1.5"
            placeholder="••••••••"
            autocomplete="off"
            required
            value={tokens[host.product] ?? ""}
            oninput={(event) => (tokens = { ...tokens, [host.product]: event.currentTarget.value })}
          />
          <button type="submit" class="cursor-pointer rounded-lg border border-secondary px-3.5 py-1.5 text-secondary">Replace</button>
        </div>
        <span></span>
        <div class="pt-3"><TokenLinks host={host.host} pages={tokenPagesOf(host.product)} /></div>
      </form>
    </section>
  {/each}
</div>
