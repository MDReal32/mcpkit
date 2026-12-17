<script lang="ts">
  interface Props {
    value: string;
    onsearch: (value: string) => void;
  }

  const { value, onsearch }: Props = $props();
</script>

<label class="mx-2 mb-2 flex items-center gap-2 rounded-lg border border-line bg-page px-2.5 py-1.5 text-muted focus-within:border-secondary">
  <svg viewBox="0 0 24 24" class="size-4 shrink-0" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <circle cx="11" cy="11" r="7" />
    <path d="m20 20-3.5-3.5" />
  </svg>
  <input
    type="search"
    class="w-full min-w-0 bg-transparent text-content outline-none placeholder:text-muted"
    placeholder="Search"
    aria-label="Search"
    {value}
    oninput={(event) => onsearch(event.currentTarget.value)}
  />
</label>
