<script lang="ts">
  import { ChevronDown, Coins, Layers3, Search, Wallet } from '@lucide/svelte';
  import { assetAmount, tokenUrl } from '#lib/assets/format.ts';
  import { count, short } from '#lib/format.ts';
  import type { Holding } from './types';

  let {
    holdings,
    complete,
    href,
  }: { holdings: Holding[] | null; complete: boolean; href: string } = $props();
  let details: HTMLDetailsElement;
  let summary: HTMLElement;
  let filter = $state<HTMLInputElement>();
  let search = $state('');

  const query = $derived(search.toLowerCase().trim());
  const matches = $derived(
    (holdings ?? []).filter((asset) =>
      [asset.name, asset.symbol, asset.contractAddress, asset.tokenId].some((part) =>
        part?.toLowerCase().includes(query),
      ),
    ),
  );

  function toggle() {
    if (details.open) filter?.focus({ preventScroll: true });
    else search = '';
  }
  function dismiss(event: PointerEvent) {
    if (details.open && event.target instanceof Node && !details.contains(event.target))
      details.open = false;
  }
  function keydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && details.open) {
      details.open = false;
      summary.focus();
    }
  }
</script>

<svelte:window onpointerdown={dismiss} onkeydown={keydown} />
<div class="holdings-control">
  <details bind:this={details} ontoggle={toggle}>
    <summary bind:this={summary}>
      <span>
        {holdings
          ? count(holdings.length) + (holdings.length === 1 ? ' holding' : ' holdings')
          : 'Unavailable'}
      </span>
      <ChevronDown size={14} />
    </summary>
    <div class="menu">
      {#if holdings?.length}
        <label class="search">
          <Search size={15} />
          <input
            bind:this={filter}
            bind:value={search}
            type="search"
            placeholder="Search tokens or collections"
            aria-label="Search token holdings"
          />
        </label>
      {/if}
      <div class="results">
        {#each matches.slice(0, 25) as item (item.contractAddress + '/' + item.tokenId)}
          <a class="result" href={tokenUrl(item.contractAddress, item.tokenId)}>
            <span class="icon">
              {#if item.standard === 'ERC-20'}<Coins size={15} />{:else}<Layers3 size={15} />{/if}
            </span>
            <span class="item">
              <strong>{item.name || item.symbol || short(item.contractAddress)}</strong>
              <small>{item.standard}{item.tokenId !== null ? ' · #' + item.tokenId : ''}</small>
            </span>
            <span class="quantity">
              {item.standard === 'ERC-20'
                ? assetAmount(item.amount, item.decimals, item.symbol)
                : BigInt(item.amount).toLocaleString('en-US')}
            </span>
          </a>
        {:else}
          <p>
            {holdings === null
              ? 'Holdings unavailable.'
              : search
                ? 'No matching holdings.'
                : 'No holdings found in indexed transfers.'}
          </p>
        {/each}
      </div>
      {#if holdings && !complete}<p class="coverage">
          Based on partially indexed token transfers.
        </p>{/if}
      <a class="all" {href} onclick={() => (details.open = false)}>View all assets</a>
    </div>
  </details>
  <a class="holdings-link" {href} aria-label="View all assets" title="View all assets">
    <Wallet size={16} />
  </a>
</div>

<style>
  .holdings-control {
    display: flex;
    gap: 7px;
    align-items: stretch;
  }
  details {
    position: relative;
    min-width: 0;
    flex: 1;
  }
  summary,
  .holdings-link {
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 6px);
    min-height: 33px;
    display: flex;
    align-items: center;
    color: var(--ink);
  }
  summary {
    list-style: none;
    cursor: pointer;
    justify-content: space-between;
    gap: 12px;
    padding: 4px 11px;
    font-size: 0.83rem;
  }
  summary :global(svg) {
    color: var(--muted);
    flex-shrink: 0;
  }
  summary::-webkit-details-marker {
    display: none;
  }
  summary:hover,
  .holdings-link:hover {
    background: var(--accent-tint);
  }
  a.holdings-link {
    width: 35px;
    justify-content: center;
    background: var(--tint);
    color: var(--ink);
  }
  .menu {
    position: absolute;
    top: calc(100% + 5px);
    left: 0;
    z-index: 4;
    width: calc(100% + 42px);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 9px);
    box-shadow: var(--popup-shadow, 0 7px 22px #1017221f);
    overflow: hidden;
    font-size: 0.81rem;
  }
  .search {
    display: flex;
    align-items: center;
    gap: 7px;
    margin: 10px;
    padding: 6px 9px;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 5px);
    color: var(--muted);
    background: var(--paper);
  }
  .search input {
    width: 100%;
    min-width: 0;
    border: 0;
    color: var(--ink);
    background: transparent;
  }
  .results {
    max-height: 230px;
    overflow: auto;
    overscroll-behavior: contain;
  }
  .results p {
    padding: 15px 12px;
    font-size: 0.8rem;
    color: var(--muted);
  }
  .result {
    padding: 7px 10px;
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .result:hover {
    background: var(--paper);
    text-decoration: none;
  }
  .item {
    flex: 1;
    min-width: 0;
  }
  .item strong,
  .item small {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .item strong {
    font-weight: 550;
  }
  .item small {
    color: var(--muted);
  }
  .icon {
    color: var(--muted);
    display: grid;
    place-items: center;
    background: var(--tint);
    width: 26px;
    height: 26px;
    border-radius: 50%;
    flex-shrink: 0;
  }
  .quantity {
    max-width: 41%;
    color: var(--ink);
    text-align: right;
    overflow-wrap: anywhere;
  }
  .coverage {
    margin: 8px 10px;
    color: var(--muted);
    font-size: 0.76rem;
  }
  .all {
    display: block;
    padding: 8px;
    border-top: 1px solid var(--line);
    text-align: center;
    background: var(--paper);
  }
</style>
