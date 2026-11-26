<script lang="ts">
  import type { Asset, Catalog, Filters } from './types';
  import type { PageResult } from '#lib/types.ts';
  import Frame from '#lib/detail/Frame.svelte';
  import ListFooter from '#lib/detail/ListFooter.svelte';
  import ListFilters from '#lib/detail/ListFilters.svelte';
  import Pager from '#lib/detail/Pager.svelte';
  import Coverage from './Coverage.svelte';
  import Empty from '#lib/detail/Empty.svelte';
  import { count } from '#lib/format.ts';
  import TokenCell from './TokenCell.svelte';
  import WindowFilter from './WindowFilter.svelte';
  import './assets.css';

  let {
    result,
    kind,
    filters,
    path,
  }: { result: PageResult<Asset>; kind: Catalog; filters: Filters; path: string } = $props();
  const titles = {
    tokens: 'Token Tracker',
    collections: 'Top NFTs',
    topMints: 'Top Mints',
  };
  const notes = {
    tokens: 'Ranked by indexed transfers.',
    collections: 'Ranked by indexed ERC-721 and ERC-1155 transfers.',
    topMints: 'NFT collections ranked by indexed mint events from the null address.',
  };
  const exactAddress = $derived(
    /^0x[0-9a-f]{40}$/i.test(filters.q) ? filters.q.toLowerCase() : null,
  );
  const title = $derived(titles[kind]);
  const base = $derived(path.split('?')[0]);
  const hasFilters = $derived(!!(filters.q || filters.days || filters.standard));
</script>

<svelte:head><title>{title} | PopcatScan</title></svelte:head>
<Frame {title} subtitle={kind === 'tokens' ? '(ERC-20)' : ''} trail={title}>
  <section class="explorer-card">
    <div class="explorer-toolbar">
      <div>
        A total of <strong>{count(result.total)}</strong>
        {kind === 'tokens' ? 'token contracts' : 'collections'} found
        <small class="list-subtitle">{notes[kind]}</small>
      </div>
      <div class="list-actions">
        <ListFilters
          label={kind === 'tokens' ? 'Find a token' : 'Find a collection'}
          active={hasFilters}
          search
        >
          <form class="asset-filters" method="GET" action={base}>
            {#if result.pageSize !== 25}<input
                type="hidden"
                name="pageSize"
                value={result.pageSize}
              />{/if}
            <label class="asset-wide">
              Find a {kind === 'tokens' ? 'token' : 'collection'}
              <input
                name="q"
                type="search"
                placeholder="Name, symbol or contract address"
                value={filters.q}
                maxlength="100"
              />
            </label>
            {#if kind !== 'tokens'}<label>
                Standard<select name="standard" value={filters.standard}>
                  <option value="">All NFT standards</option><option value="ERC-721">
                    ERC-721
                  </option><option value="ERC-1155">ERC-1155</option>
                </select>
              </label>{/if}
            <WindowFilter value={filters.days} />
            <button type="submit">Apply</button>{#if hasFilters}<a href={base}>Clear</a>{/if}
          </form>
        </ListFilters>
        <Pager page={result.page} pageSize={result.pageSize} total={result.total} {path} />
      </div>
    </div>
    {#if result.items.length}
      <div class="explorer-table-scroll">
        <table>
          <thead>
            <tr>
              <th scope="col" aria-label="Rank">#</th><th scope="col">
                {kind === 'tokens' ? 'Token' : 'Collection'}
              </th>
              <th scope="col">Standard</th>
              {#if kind === 'topMints'}<th scope="col" class="explorer-right">Mint Events</th>{/if}
              <th scope="col" class="explorer-right">Transfers</th>
              {#if kind !== 'tokens'}<th
                  scope="col"
                  class="explorer-right"
                  title="Sales matched to indexed marketplace orders in this period"
                >
                  Sales
                </th>{/if}
              <th scope="col" class="explorer-right">{kind === 'tokens' ? 'Holders' : 'Owners'}</th>
              {#if kind !== 'tokens'}<th
                  scope="col"
                  class="explorer-right"
                  title="Distinct token IDs with a positive indexed balance"
                >
                  Total Assets
                </th>{/if}
              <th scope="col" class="explorer-right">Latest Transfer Block</th>
            </tr>
          </thead><tbody>
            {#each result.items as item (item.address)}
              <tr>
                <td class="explorer-muted">{item.rank === null ? '—' : count(item.rank)}</td><td>
                  <TokenCell {item} address={item.address} />
                </td>
                <td><span class="explorer-method">{item.standard}</span></td>
                {#if kind === 'topMints'}<td class="explorer-right">
                    {count(item.mintCount)}
                  </td>{/if}
                <td class="explorer-right">{count(item.transferCount)}</td>
                {#if kind !== 'tokens'}<td class="explorer-right">
                    <a
                      href={'/nft-trades?contract=' +
                        item.address +
                        (filters.days ? '&days=' + encodeURIComponent(filters.days) : '')}
                    >
                      {item.saleCount == null ? '—' : count(item.saleCount)}
                    </a>
                  </td>{/if}
                <td class="explorer-right">
                  <a href={'/token/' + item.address + '?tab=holders'}>{count(item.holderCount)}</a>
                </td>
                {#if kind !== 'tokens'}<td class="explorer-right">
                    {item.itemCount == null ? '—' : count(item.itemCount)}
                  </td>{/if}
                <td class="explorer-right">
                  {#if item.lastTransferBlock !== null}<a href={'/block/' + item.lastTransferBlock}>
                      {count(item.lastTransferBlock)}
                    </a>{:else}—{/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else if exactAddress && result.total === 0}
      <div class="explorer-empty">
        <strong>No matching contract in the indexed ranking</strong>
        <a href={'/token/' + exactAddress}>Look up this contract</a>
      </div>
    {:else}
      <Empty
        title={hasFilters || result.page > 1
          ? 'No matching records on this page'
          : kind === 'tokens'
            ? 'No indexed ERC-20 tokens'
            : kind === 'topMints'
              ? 'No indexed NFT mints'
              : 'No indexed NFT collections'}
        body={hasFilters || result.page > 1
          ? 'Change the filters or return to the first page.'
          : 'Records appear when the indexer observes matching contract events.'}
      />
    {/if}
    <ListFooter {path} page={result.page} pageSize={result.pageSize} total={result.total} />
    <Coverage showExample={kind === 'tokens' && !hasFilters && result.total === 0} />
  </section>
</Frame>
