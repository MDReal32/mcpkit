<script lang="ts">
  import { onMount } from "svelte";

  import { DELETE_STEPS } from "./const";

  interface Props {
    name: string;
    ondelete: () => void;
    oncancel: () => void;
  }

  const { name, ondelete, oncancel }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  let step = $state(0);

  const current = $derived(DELETE_STEPS[step]);

  const accept = () => {
    if (step + 1 < DELETE_STEPS.length) {
      step += 1;
      return;
    }
    dialog?.close();
    ondelete();
  };

  const refuse = () => {
    dialog?.close();
    oncancel();
  };

  onMount(() => {
    dialog?.showModal();
  });
</script>

<dialog
  bind:this={dialog}
  class="m-auto w-full max-w-sm rounded-xl border border-line bg-surface p-6 text-content backdrop:bg-black/40"
  oncancel={refuse}
>
  <p class="mb-5 text-lg">{current.question(name)}</p>
  <div class="flex flex-wrap justify-end gap-2">
    <button type="button" class="cursor-pointer rounded-lg bg-fail px-3.5 py-1.5 text-on-primary" onclick={accept}>Yes</button>
    {#each current.refusals as refusal (refusal)}
      <button type="button" class="cursor-pointer rounded-lg border border-line px-3.5 py-1.5" onclick={refuse}>{refusal}</button>
    {/each}
  </div>
</dialog>
