<script lang="ts">
  import ReportTools from '#lib/reports/ReportTools.svelte';
  import { enhance, type SubmitFunction } from '$app/forms';
  import { invalidate } from '$app/navigation';
  import { onMount } from 'svelte';
  import { ImageOff, RotateCw } from '@lucide/svelte';
  import Frame from '#lib/detail/Frame.svelte';
  import CopyButton from '#lib/detail/CopyButton.svelte';
  import { datetime, num } from '#lib/detail/format.ts';
  import { zeroAddress } from './format.ts';
  import type { NftItem } from './nft.ts';

  let { item, notices, notice }: { item: NftItem; notices:string[]; notice: string } = $props();
  let refreshForm = $state<HTMLFormElement>();
  let submitting = $state(false);
  const title = $derived(item.metadata?.name || (item.collection ?? 'NFT') + ' #' + item.id);
  const base = $derived('/nft/' + item.address + '/' + item.id);
  const refresh: SubmitFunction = () => {
    submitting = true;
    return async ({ update }) => {
      try { await update({ reset: false }); }
      finally { submitting = false; }
    };
  };
  onMount(() => {
    if (item.live && !item.checkedAt && !item.refreshing) refreshForm?.requestSubmit();
  });
  $effect(() => {
    if (!item.refreshing || submitting) return;
    const timer = window.setInterval(() => { void invalidate('explorer:nft-item'); }, 2500);
    return () => clearInterval(timer);
  });
</script>

<Frame title="NFT" subtitle={title} trail="NFT item">
  <ReportTools kind="nft" address={item.address} tokenId={item.id} {notices} live={item.live}/>
  <div class="nft-grid">
    <section class="explorer-card artwork" aria-label="NFT image">
      {#if item.hasImage}
        <img src={base + '/image?v=' + item.updatedAt} alt={title} width="512" height="512" />
      {:else}
        <div class="placeholder"><ImageOff size={32} strokeWidth={1.25} /><span>
          {submitting || item.refreshing ? 'Retrieving artwork…' : 'Image unavailable'}
        </span></div>
      {/if}
    </section>
    <section class="explorer-card details">
      <h2>Item details</h2>
      <dl>
        <div><dt>Collection</dt><dd><a href={'/token/' + item.address}>{item.collection ?? 'View collection'}</a></dd></div>
        <div><dt>Contract address</dt><dd><a href={'/address/' + item.address}>{item.address}</a> <CopyButton value={item.address} label="contract address" /></dd></div>
        <div><dt>Token ID</dt><dd>{item.id}</dd></div>
        <div><dt>Token standard</dt><dd>{item.standard}</dd></div>
        <div><dt>{item.standard === 'ERC-721' ? 'Last recorded owner' : 'Last recipient'}</dt><dd>
          {#if item.recipient === zeroAddress}Burned{:else}<a href={'/address/' + item.recipient}>{item.recipient}</a>{/if}
        </dd></div>
        <div><dt>Last transfer</dt><dd><a href={'/tx/' + item.lastTransfer}>Block #{num(item.lastBlock)}</a> · <a href={'/nft-transfers?contract=' + item.address + '&tokenId=' + item.id}>Transfer history</a></dd></div>
      </dl>
    </section>
    <section class="explorer-card metadata">
      <div class="meta-heading">
        <h2>Metadata</h2>
        {#if item.live}
          <form method="POST" bind:this={refreshForm} use:enhance={refresh}>
            <button class="refresh" type="submit" disabled={submitting || item.refreshing}>
              <RotateCw size={14} />{submitting || item.refreshing ? 'Refreshing…' : 'Refresh Metadata'}
            </button>
          </form>
        {/if}
      </div>
      {#if item.metadata?.description}<p>{item.metadata.description}</p>{/if}
      {#if item.metadata?.attributes.length}
        <h3>Attributes</h3>
        <div class="traits">
          {#each item.metadata.attributes as trait}
            <div><span>{trait.name}</span><strong>{trait.value}</strong></div>
          {/each}
        </div>
      {/if}
      <dl>
        {#if item.uri}<div><dt>Token URI</dt><dd>
          {item.uri.startsWith('data:') ? 'On-chain data URI' : item.uri}
          <CopyButton value={item.uri} label="token URI" />
        </dd></div>{/if}
        <div><dt>Last checked</dt><dd>{item.checkedAt ? datetime(item.checkedAt) : 'Awaiting metadata'}</dd></div>
        {#if item.updatedAt && item.error}<div><dt>Stored preview</dt><dd>{datetime(item.updatedAt)}</dd></div>{/if}
      </dl>
      {#if item.error || notice}<p class="status" role="status">{item.error || notice}</p>{/if}
    </section>
  </div>
</Frame>

<style>
  .nft-grid { display:grid; grid-template-columns:minmax(220px,1fr) minmax(0,2fr); gap:16px; align-items:start; }
  .artwork { overflow:hidden; display:grid; place-items:center; aspect-ratio:1; padding:12px; }
  .artwork img { width:100%; height:100%; min-height:0; object-fit:contain; }
  .placeholder { display:grid; justify-items:center; gap:10px; color:var(--muted); font-size:.86rem; }
  .details,.metadata { padding:20px; min-width:0; } .metadata { grid-column:1/-1; }
  h2 { margin:0; font-size:1rem; } h3 { font-size:.86rem; margin:18px 0 8px; }
  dl { margin:8px 0 0; } dl>div { display:grid; grid-template-columns:minmax(105px,28%) minmax(0,1fr); gap:12px; border-bottom:1px solid var(--line); padding:12px 0; font-size:.84rem; }
  dl>div:last-child { border-bottom:none; } dt,.traits span,.status { color:var(--muted); }
  dd { margin:0; overflow-wrap:anywhere; } .meta-heading { display:flex; justify-content:space-between; align-items:center; gap:12px; }
  .refresh { display:flex; align-items:center; gap:6px; font:inherit; font-size:.8rem; padding:6px 10px; color:inherit; border:1px solid var(--line); background:transparent; border-radius:6px; cursor:pointer; }
  .refresh:disabled { opacity:.6; cursor:default; } .traits { display:flex; flex-wrap:wrap; gap:8px; }
  .traits>div { display:grid; gap:4px; padding:8px 12px; border:1px solid var(--line); border-radius:7px; max-width:100%; overflow-wrap:anywhere; }
  .traits span { font-size:.74rem; } p,.traits strong { font-size:.85rem; overflow-wrap:anywhere; } .status { margin-bottom:0; }
  @media (max-width:700px) { .nft-grid { grid-template-columns:minmax(0,1fr); } .artwork { max-height:360px; width:100%; } }
</style>
