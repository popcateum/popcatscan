<script lang="ts">
  import type { PageData } from './$types';
  import { systemAddress } from '#lib/protocol-address.ts';
  import { supportsPns } from '#lib/pns.ts';
  import { Search, Coins, Layers3, Network } from '@lucide/svelte';
  import { nameOf } from '#lib/assets/format.ts';
  import Empty from '#lib/detail/Empty.svelte';
  import '#lib/detail/detail.css';
  let { data }: { data: PageData } = $props();
  const categories = [
    ['all', 'All'],
    ['token', 'Tokens & NFTs'],
    ['address', 'Addresses'],
    ['tx', 'Transactions'],
    ['block', 'Blocks'],
  ];
</script>

<svelte:head><title>Search Results | PopcatScan</title></svelte:head>
<section class="find-header">
  <div class="container">
    <h1>Search Results</h1>
    <form action="/search" method="GET">
      <input type="hidden" name="type" value={data.type} />
      <input
        type="search"
        name="q"
        aria-label="Address, PNS name, hash, block, token name or symbol"
        placeholder={supportsPns(data.overview) ? 'Address / PNS name / Txn Hash / Block / Token' : 'Search by Address / Txn Hash / Block / Token'}
        value={data.query}
        maxlength="254"
        required
      />
      <button aria-label="Search records"><Search size={17} /></button>
    </form>
  </div>
</section>
<div class="container matches">
  <h2>
    {data.query ? 'Search results for' : 'Search the explorer'}
    {#if data.query}<strong>{data.query}</strong>{/if}
  </h2>
  <nav aria-label="Search filter">
    {#each categories as [type, label]}
      <a
        aria-current={type === data.type ? 'page' : undefined}
        href={'/search?' + new URLSearchParams({ type, q: data.query })}
      >
        {label}
      </a>
    {/each}
  </nav>
  {#if data.system || data.assets.length}
    <div class="assets">
      {#if data.system}
        <a href={data.system.href}>
          <span class="icon"><Network size={17} /></span>
          <div><strong>{data.system.name}</strong><small>{systemAddress}</small></div>
          <span class="standard">EIP-7708</span>
        </a>
      {/if}
      {#each data.assets as asset (asset.address)}<a href={'/token/' + asset.address}>
          <span class="icon">
            {#if asset.hasLogo}<img src={'/token/' + asset.address + '/logo'} alt="" width="24" height="24" />
            {:else if asset.standard === 'ERC-20'}<Coins size={17} />{:else}<Layers3 size={17} />{/if}
          </span>
          <div><strong>{nameOf(asset)}</strong><small>{asset.address}</small></div>
          <span class="standard">{asset.standard}</span>
        </a>{/each}
    </div>
  {:else}
    <div class="panel">
      <Empty
        title={data.query ? 'No matching record' : 'Find a blockchain record'}
        body={data.pnsIssue ?? (data.query
          ? 'No indexed result matched your search.'
          : 'Enter a block, transaction hash, address, token name or symbol.')}
      />
    </div>
  {/if}
</div>

<style>
  .find-header {
    padding: 30px 0;
    background: var(--tint);
    border-bottom: 1px solid var(--line);
    text-align: center;
  }
  h1 {
    font-size: 1.23rem;
    font-weight: 500;
    margin-bottom: 12px;
  }
  form {
    display: flex;
    max-width: 620px;
    margin: auto;
  }
  input[type='search'] {
    flex: 1;
    min-width: 0;
    border: 1px solid var(--line);
    border-right: 0;
    border-radius: var(--control-radius, 8px 0 0 8px);
    padding: 12px;
    color: var(--ink);
    background: var(--panel);
  }
  form button {
    width: 50px;
    border: 0;
    border-radius: var(--control-radius, 0 8px 8px 0);
    color: white;
    background: var(--primary);
  }
  .matches {
    max-width: 820px;
    padding-block: 30px 60px;
    min-height: 42vh;
  }
  h2 {
    font-size: 0.96rem;
    font-weight: 400;
    overflow-wrap: anywhere;
  }
  nav {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 12px 0 18px;
  }
  nav a,
  .standard {
    background: var(--panel);
    border: 1px solid var(--line);
    padding: 3px 9px;
    border-radius: var(--control-radius, 1rem);
    color: var(--ink);
    font-size: 0.78rem;
  }
  nav a[aria-current='page'] {
    color: white;
    background: var(--primary);
    border-color: var(--primary);
  }
  .assets {
    display: grid;
    gap: 8px;
  }
  .assets a {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 8px);
    background: var(--panel);
    color: var(--ink);
  }
  .assets a:hover {
    background: var(--tint);
    text-decoration: none;
  }
  strong {
    font-weight: 500;
  }
  small {
    display: block;
    overflow-wrap: anywhere;
    color: var(--muted);
    font-size: 0.82rem;
  }
  .icon {
    width: 30px;
    height: 30px;
    background: var(--tint);
    border-radius: 50%;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--muted);
  }
  .standard {
    margin-left: auto;
    white-space: nowrap;
    font-size: 0.71rem;
  }
</style>
