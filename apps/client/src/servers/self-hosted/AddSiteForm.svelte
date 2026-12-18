<script lang="ts">
  import { onMount } from "svelte";
  import { checkHost } from "./api/check-host";
  import { findHost } from "./api/find-host";
  import { closeFormSession, pingFormSession } from "./api/form-session";
  import type { CheckOutcome } from "./check-outcome";
  import { FIND_DELAY_MS, PING_INTERVAL_MS } from "./const";
  import type { HostForm } from "./host-form";
  import type { HostLookup } from "./host-lookup";
  import type { SitePrefill } from "./site-prefill";
  import type { SelfHostedProduct } from "./self-hosted-product";
  import TokenLinks from "./TokenLinks.svelte";

  interface Props {
    server: string;
    products: SelfHostedProduct[];
    prefill: SitePrefill | null;
    onadd: (name: string, products: Record<string, HostForm>) => Promise<boolean>;
  }

  const { server, products, prefill, onadd }: Props = $props();

  let name = $state("");
  let forms = $state<Record<string, HostForm>>({});
  let saving = $state(false);
  let checking = $state<Record<string, boolean>>({});
  let outcomes = $state<Record<string, CheckOutcome>>({});
  let lookups = $state<Record<string, HostLookup>>({});
  const findTimers: Record<string, ReturnType<typeof setTimeout>> = {};

  const formOf = (product: string) => forms[product] ?? { host: "", token: "" };

  const setField = (product: string, field: keyof HostForm, value: string) => {
    forms = { ...forms, [product]: { ...formOf(product), [field]: value } };
    const { [product]: _, ...others } = outcomes;
    outcomes = others;
  };

  const find = async (product: string, host: string) => {
    lookups = { ...lookups, [product]: { state: "finding" } };
    try {
      const found = await findHost(server, product, host);
      if (formOf(product).host === host) {
        lookups = { ...lookups, [product]: { state: "found", found } };
      }
    } catch (error) {
      if (formOf(product).host === host) {
        const reason = error instanceof Error ? error.message : String(error);
        lookups = { ...lookups, [product]: { state: "failed", reason } };
      }
    }
  };

  const setHost = (product: string, host: string) => {
    setField(product, "host", host);
    clearTimeout(findTimers[product]);
    const { [product]: _, ...others } = lookups;
    lookups = others;
    if (host.trim() !== "") {
      findTimers[product] = setTimeout(() => find(product, host), FIND_DELAY_MS);
    }
  };

  const keepSessionAlive = (session: string) => {
    const ping = async () => {
      if (!(await pingFormSession(session))) {
        clearInterval(timer);
      }
    };
    const close = () => closeFormSession(session);
    const timer = setInterval(ping, PING_INTERVAL_MS);
    ping();
    window.addEventListener("pagehide", close);
    return () => {
      clearInterval(timer);
      window.removeEventListener("pagehide", close);
      close();
    };
  };

  onMount(() => {
    if (!prefill) {
      return;
    }
    name = prefill.name;
    if (products.some((product) => product.name === prefill.product) && prefill.host !== "") {
      setField(prefill.product, "host", prefill.host);
      find(prefill.product, prefill.host);
    }
    return prefill.session ? keepSessionAlive(prefill.session) : undefined;
  });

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
    {@const lookup = lookups[product.name]}

    <h2 class="col-span-2 pt-3 font-semibold">{product.title}</h2>
    <label class="text-muted" for="{product.name}-host">Host</label>
    <div class="flex items-center gap-2">
      <input
        id="{product.name}-host"
        class="min-w-0 flex-1 rounded-lg border border-line bg-page px-3 py-1.5"
        placeholder="{product.name}.company.com"
        autocomplete="off"
        value={form.host}
        oninput={(event) => setHost(product.name, event.currentTarget.value)}
      />
      {#if lookup?.state === "found"}
        <span class="text-success" title={lookup.found.version ?? undefined}>✓ {lookup.found.version ?? ""}</span>
      {:else if lookup?.state === "finding"}
        <span class="text-muted">…</span>
      {/if}
    </div>
    {#if lookup?.state === "failed"}
      <span></span>
      <p class="text-fail">✗ {lookup.reason}</p>
    {/if}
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
    {#if lookup?.state === "found"}
      <span></span>
      <TokenLinks host={form.host} pages={product.tokenPages} />
    {/if}
  {/each}
  <div class="col-span-2 flex justify-end pt-3">
    <button type="submit" class="cursor-pointer rounded-lg bg-primary px-3.5 py-1.5 text-on-primary disabled:opacity-60" disabled={saving}>Save</button>
  </div>
</form>
