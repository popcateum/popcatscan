<script lang="ts">
  import { onDestroy } from 'svelte';

  let { value, label = 'value' }: { value: string; label?: string } = $props();
  let message = $state('');
  let timer: ReturnType<typeof setTimeout>;

  async function copy() {
    try {
      await navigator.clipboard.writeText(value);
      message = 'Copied';
    } catch {
      message = 'Unable to copy';
    }
    clearTimeout(timer);
    timer = setTimeout(() => {
      message = '';
    }, 1600);
  }
  onDestroy(() => clearTimeout(timer));
</script>

<span class="explorer-copy-wrap">
  <button
    class="explorer-copy"
    type="button"
    onclick={copy}
    title={'Copy ' + label}
    aria-label={'Copy ' + label}
  >
    {#if message === 'Copied'}
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m5 12 4 4L19 6" /></svg>
    {:else}
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <rect x="8" y="8" width="12" height="13" rx="2" /><path
          d="M15 5V4a1 1 0 0 0-1-1H5a2 2 0 0 0-2 2v10a1 1 0 0 0 1 1h1"
        />
      </svg>
    {/if}
  </button>
  {#if message}<span class="explorer-copy-feedback" role="status">{message}</span>{/if}
</span>
