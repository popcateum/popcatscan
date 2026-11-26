<script lang="ts">
  import { invalidateAll } from '$app/navigation';
  import { Info, RefreshCw } from '@lucide/svelte';
  import type { PageData } from './$types';
  import { num } from '#lib/detail/format.ts';
  import Empty from '#lib/detail/Empty.svelte';
  import Frame from '#lib/detail/Frame.svelte';
  import ListDownload from '#lib/detail/ListDownload.svelte';
  import ListFilters from '#lib/detail/ListFilters.svelte';
  import ListFooter from '#lib/detail/ListFooter.svelte';
  import Pager from '#lib/detail/Pager.svelte';
  import Cell from '#lib/blockchain/Cell.svelte';
  import { hasSearch, views, type Row } from '#lib/blockchain/views.ts';

  let { data }: { data: PageData } = $props();
  let absolute = $state(false);
  let refreshing = $state(false);
  const view = $derived(views[data.slug]);
  const list = $derived(data.result);
  const hasSource = $derived(list.status === 'ready' || list.status === 'partial');
  const statusTitles = {
    unsupported: 'Feature unavailable on this network',
    unconfigured: 'Data source not configured',
    unavailable: 'Data source temporarily unavailable',
    partial: 'Limited coverage',
    ready: '',
  };
  function inIndex(row: Row) {
    if (typeof row.blockIndexed === 'boolean') return row.blockIndexed;
    if ((view.kind === 'internal' || view.kind === 'forks') && typeof row.indexed === 'boolean')
      return row.indexed;
    const latest = data.overview?.latestBlock;
    const size = data.overview?.totalBlocks ?? 0;
    const height = Number(row.blockNumber);
    return (
      latest != null && Number.isSafeInteger(height) && height <= latest && height > latest - size
    );
  }
  async function refresh() {
    refreshing = true;
    try {
      await invalidateAll();
    } finally {
      refreshing = false;
    }
  }
</script>

<svelte:head><title>{view.title} | PopcatScan</title></svelte:head>
<Frame title={view.title} trail={view.title}>
  <section class="explorer-card" aria-label={view.title}>
    {#if view.kind === 'verified'}<div class="explorer-toolbar"><a href="/verifyContract">Verify &amp; Publish a contract</a></div>{/if}
    {#snippet filters()}
      {#if view.kind === 'internal'}
        <form action="/txsInternal" method="GET" class="block-filter">
          {#if list.pageSize !== 25}<input
              type="hidden"
              name="pageSize"
              value={list.pageSize}
            />{/if}
          <label for="trace-block">Block number</label>
          <input
            id="trace-block"
            name="block"
            type="text"
            inputmode="numeric"
            pattern="[0-9]+"
            placeholder="Recent blocks"
            value={data.block}
          />
          <button>View calls</button>
          {#if data.block}<a href="/txsInternal">Clear</a>{/if}
        </form>
      {:else if hasSearch(view.kind) && (hasSource || data.q)}
        <form action={'/' + data.slug} method="GET" class="block-filter">
          {#if list.pageSize !== 25}<input
              type="hidden"
              name="pageSize"
              value={list.pageSize}
            />{/if}
          <label for="activity-query">Search {view.plural}</label>
          <input
            id="activity-query"
            name="q"
            type="search"
            maxlength="160"
            placeholder={view.kind === 'verified'
              ? 'Contract name, address, code hash or block'
              : 'Exact address, hash or block height'}
            value={data.q}
          />
          <button>Search</button>
          {#if data.q}<a href={'/' + data.slug}>Clear</a>{/if}
        </form>
      {/if}
    {/snippet}
    {#if !hasSource && view.kind === 'internal'}{@render filters()}{/if}
    {#snippet coverage()}
      {#if list.note || list.fromBlock != null || list.toBlock != null || !hasSource}
        <div class="coverage">
          <Info size={16} aria-hidden="true" />
          <div>
            {#if statusTitles[list.status]}<strong>{statusTitles[list.status]}</strong>{/if}
            {#if list.note}<p>{list.note}</p>{/if}
            {#if list.fromBlock != null && list.toBlock != null}
              <small>
                {list.fromBlock === list.toBlock ? 'Block' : 'Block range'}
                {num(list.fromBlock)}{list.fromBlock !== list.toBlock
                  ? ' – ' + num(list.toBlock)
                  : ''}
              </small>
            {/if}
          </div>
        </div>
      {/if}
    {/snippet}
    {#if hasSource || list.items.length}
      <div class="explorer-toolbar">
        <div class="total">
          <span>
            A total of <strong>{num(list.total)}</strong>
            {list.total === 1 ? view.singular : view.plural}
          </span>
          {#if view.kind === 'pending'}
            <button class="refresh" type="button" onclick={refresh} disabled={refreshing}>
              <RefreshCw size={13} />{refreshing ? 'Refreshing' : 'Refresh'}
            </button>
          {/if}
        </div>
        <div class="list-actions">
          {#if view.kind === 'internal' || hasSearch(view.kind)}
            <ListFilters
              label={view.kind === 'internal' ? 'Inspect block' : 'Search'}
              search
              active={!!(data.q || data.block)}
            >
              {@render filters()}
            </ListFilters>
          {/if}
          <ListDownload items={list.items} filename={view.kind + '-' + list.page} />
          <Pager page={list.page} pageSize={list.pageSize} total={list.total} path={data.path} />
        </div>
      </div>
      {#if list.status === 'partial'}{@render coverage()}{/if}
      <div class="explorer-table-scroll">
        <table>
          <thead>
            <tr>
              {#each view.columns as col (col.key)}
                <th scope="col">
                  {#if col.display === 'timestamp'}
                    <button
                      class="explorer-text-button"
                      aria-pressed={absolute}
                      title="Switch between age and UTC timestamp"
                      onclick={() => (absolute = !absolute)}
                    >
                      {col.label === 'Block Time'
                        ? absolute
                          ? 'Date Time (UTC)'
                          : 'Age'
                        : col.label + (absolute ? ' (UTC)' : '')}
                    </button>
                  {:else}{col.label}{/if}
                </th>
              {/each}
            </tr>
          </thead>
          <tbody>
            {#each list.items as row, i}
              <tr>
                {#each view.columns as col (col.key)}
                  <td>
                    <Cell
                      {row}
                      {col}
                      now={data.now}
                      {absolute}
                      rank={(list.page - 1) * list.pageSize + i + 1}
                      indexed={inIndex(row)}
                    />
                  </td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      {#if !list.items.length}
        <Empty
          title={'No ' + view.plural + (list.total ? ' on this page' : ' found')}
          body={list.total ? 'Use the page controls to return to available results.' : ''}
        />
      {/if}
      <ListFooter page={list.page} pageSize={list.pageSize} total={list.total} path={data.path} />
      {#if list.status !== 'partial'}{@render coverage()}{/if}
    {:else}{@render coverage()}{/if}
  </section>
</Frame>

<style>
  .list-actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.45rem;
  }
  .list-actions .block-filter {
    display: flex;
    flex-wrap: wrap;
    align-items: stretch;
    border: 0;
  }
  .list-actions .block-filter :is(input, label) {
    width: 100%;
  }
  .coverage,
  .block-filter,
  .total,
  .refresh {
    display: flex;
    align-items: center;
    gap: 0.65rem;
  }
  .coverage {
    align-items: flex-start;
    color: var(--muted);
    padding: 1rem 1.25rem;
    font-size: 0.85rem;
    overflow-wrap: anywhere;
  }
  .coverage > :global(svg) {
    flex: none;
    margin-top: 0.12rem;
    color: var(--blue);
  }
  .coverage strong {
    display: block;
    color: var(--ink);
    font-weight: 570;
  }
  .coverage small {
    display: block;
    font-size: 0.77rem;
  }
  .coverage > div > * + * {
    margin-top: 0.22rem;
  }
  .coverage:has(+ div),
  .block-filter {
    border-bottom: 1px solid var(--line);
  }
  .block-filter,
  .total {
    flex-wrap: wrap;
  }
  .block-filter {
    padding: 1rem 1.25rem;
    font-size: 0.83rem;
  }
  .block-filter label {
    font-weight: 550;
  }
  .block-filter input,
  .block-filter button,
  .refresh {
    border: 1px solid var(--line);
    border-radius: 0.4rem;
    background: var(--panel);
    color: var(--ink);
    padding: 0.35rem 0.65rem;
    font: inherit;
  }
  .block-filter input {
    max-width: 100%;
    width: 10rem;
  }
  .block-filter input[type='search'] {
    width: min(100%, 21rem);
  }
  .block-filter button,
  .refresh {
    color: var(--blue);
  }
  .refresh {
    gap: 0.35rem;
    font-size: 0.75rem;
  }
  .refresh:disabled {
    opacity: 0.55;
  }
</style>
