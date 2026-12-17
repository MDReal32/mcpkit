<script lang="ts">
  import { checkHost } from "./api/check-host";
  import type { CheckOutcome } from "./check-outcome";
  import type { HostForm } from "./host-form";
  import type { SelfHostedProduct } from "./self-hosted-product";
  import { tokenPageUrl } from "./token-page-url";

  interface Props {
    server: string;
    products: SelfHostedProduct[];
    onadd: (name: string, products: Record<string, HostForm>) => Promise<boolean>;
  }

  const { server, products, onadd }: Props = $props();

  let name = $state("");
  let forms = $state<Record<string, HostForm>>({});
  let saving = $state(false);
  let checking = $state<Record<string, boolean>>({});
  let outcomes = $state<Record<string, CheckOutcome>>({});

  const formOf = (product: string) => forms[product] ?? { host: "", token: "" };

  const setField = (product: string, field: keyof HostForm, value: string) => {
    forms = { ...forms, [product]: { ...formOf(product), [field]: value } };
    const { [product]: _, ...others } = outcomes;
    outcomes = others;
  };

  const check = async (product: string) => {
    checking = { ...checking, [product]: true };
    try {
      const result = await checkHost(server, product, formOf(product));
      outcomes = { ...outcomes, [product]: { passed: true, result } };
    } catch (error) {
      const reason = error instanceof Error ? error.message : String(error);
      outcomes = { ...outcomes, [product]: { passed: false, reason } };
    } finally {
      checking = { ...checking, [product]: false };
    }
  };

  const submit = async (event: SubmitEvent) => {
    event.preventDefault();
    const filled = Object.entries(forms).filter(([, form]) => form.host.trim() !== "" || form.token.trim() !== "");
    const unchecked = filled.filter(([product]) => !outcomes[product]?.passed);
    if (unchecked.length > 0) {
      const failures = Object.fromEntries(
        unchecked.map(([product]) => [product, outcomes[product] ?? { passed: false, reason: "Not checked" }])
      );
      outcomes = { ...outcomes, ...failures };
      return;
    }
    saving = true;
    try {
      await onadd(name.trim(), Object.fromEntries(filled));
    } finally {
      saving = false;
    }
  };
</script>

<form class="grid max-w-xl grid-cols-[8rem_1fr] items-center gap-x-4 gap-y-3 px-8 py-6" onsubmit={submit}>
  <label class="text-muted" for="site-name">Name</label>
  <input id="site-name" class="rounded-lg border border-line bg-page px-3 py-1.5" bind:value={name} required autocomplete="off" />
  {#each products as product (product.name)}
    {@const form = formOf(product.name)}
    {@const tokenPage = tokenPageUrl(form.host, product.tokenPage)}
    <h2 class="col-span-2 pt-3 font-semibold">{product.title}</h2>
    <label class="text-muted" for="{product.name}-host">Host</label>
    <input
      id="{product.name}-host"
      class="rounded-lg border border-line bg-page px-3 py-1.5"
      placeholder="{product.name}.company.com"
      autocomplete="off"
      value={form.host}
      oninput={(event) => setField(product.name, "host", event.currentTarget.value)}
    />
    <label class="text-muted" for="{product.name}-token">Token</label>
    <div class="flex gap-2">
      <input
        id="{product.name}-token"
        type="password"
        class="min-w-0 flex-1 rounded-lg border border-line bg-page px-3 py-1.5"
        autocomplete="off"
        value={form.token}
        oninput={(event) => setField(product.name, "token", event.currentTarget.value)}
      />
      <button
        type="button"
        class="cursor-pointer rounded-lg border border-secondary px-3.5 py-1.5 text-secondary disabled:cursor-default disabled:opacity-60"
        disabled={checking[product.name] || form.host.trim() === "" || form.token.trim() === ""}
        onclick={() => check(product.name)}
      >
        Check
      </button>
    </div>
    {#if outcomes[product.name]}
      {@const outcome = outcomes[product.name]}
      <span></span>
      {#if outcome.passed}
        <p class="text-success">✓ {outcome.result.version} · {outcome.result.tools}</p>
      {:else}
        <p class="text-fail">✗ {outcome.reason}</p>
      {/if}
    {/if}
    {#if tokenPage}
      <span></span>
      <a class="text-secondary underline" href={tokenPage} target="_blank" rel="noopener noreferrer">Create a personal access token ↗</a>
    {/if}
  {/each}
  <div class="col-span-2 flex justify-end pt-3">
    <button type="submit" class="cursor-pointer rounded-lg bg-primary px-3.5 py-1.5 text-on-primary disabled:opacity-60" disabled={saving}>Save</button>
  </div>
</form>
