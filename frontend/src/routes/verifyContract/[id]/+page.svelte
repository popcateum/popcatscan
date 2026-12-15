<script lang="ts">
  import { invalidate } from '$app/navigation';
  import { onMount } from 'svelte';
  import Frame from '#lib/detail/Frame.svelte';
  import type { PageData } from './$types';
  import '../verification.css';
  let { data }: { data: PageData } = $props();
  const ticket = $derived(data.ticket);
  const pending = $derived(ticket.status === 'queued' || ticket.status === 'running');
  const titles = { queued: 'Queued', running: 'Checking deployed bytecode', verified: 'Contract source verified',
    failed: 'Verification failed', superseded: 'Verification block changed' };
  onMount(() => {
    let loading = false;
    const timer = setInterval(async () => {
      if (!pending || loading || document.hidden) return;
      loading = true;
      try { await invalidate('explorer:verification'); } finally { loading = false; }
    }, 1600);
    return () => clearInterval(timer);
  });
</script>

<svelte:head><title>Contract Verification Status · PopcatScan</title></svelte:head>
<Frame title="Contract Verification Status" trail="Verification status">
  <section class="explorer-card verify-panel" aria-live="polite">
    <h2>{titles[ticket.status]}</h2>
    <p><a class="explorer-code" href={'/address/' + ticket.address}>{ticket.address}</a><br />
      {ticket.contract} · Solidity v{ticket.compiler}</p>
    {#if pending}
      <p>The result will appear here when the compiler finishes.</p>
      <a href="?refresh" data-sveltekit-reload>Refresh status</a>
    {:else if ticket.status === 'verified'}
      {#if ticket.matchType === 'Exact Match'}
        <p><strong>Exact Match</strong> · Creation bytecode, constructor arguments and deployed runtime all match.</p>
      {:else}
        <p><strong>Runtime Match</strong> · The deployed runtime matches. Creation code and constructor arguments remain unverified.</p>
      {/if}
      <a class="verify-button" href={'/contractsVerified/' + ticket.address}>View verified source</a>
    {:else}
      <p class="verify-note">{ticket.message || 'Submit the source against the current chain to verify this contract.'}</p>
      <a class="verify-button" href={'/verifyContract?address=' + ticket.address}>Submit again</a>
    {/if}
  </section>
</Frame>
