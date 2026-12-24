<script lang="ts">
  import type { PageData } from './$types';
  import Frame from '#lib/detail/Frame.svelte';
  import LatestBlockRefresh from '#lib/LatestBlockRefresh.svelte';
  import ListDownload from '#lib/detail/ListDownload.svelte';
  import ListFooter from '#lib/detail/ListFooter.svelte';
  import ListStats from '#lib/detail/ListStats.svelte';
  import CopyButton from '#lib/detail/CopyButton.svelte';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import Pager from '#lib/detail/Pager.svelte';
  import Empty from '#lib/detail/Empty.svelte';
  import { age, datetime, num, short, units } from '#lib/detail/format.ts';
  let { data }: { data: PageData } = $props();
  let absolute = $state(false);
  const listed = $derived(data.result.items);
  const showBurn = $derived(listed.some((b) => b.baseFeePerGas !== null));
</script>

<svelte:head><title>Blocks | PopcatScan</title></svelte:head>
{#if data.result.page === 1 && data.overview?.dataMode === 'live'}
  <LatestBlockRefresh hash={listed[0]?.hash ?? null} live={true} />
{/if}
<Frame title="Blocks" trail="Blocks">
  <ListStats summary={data.summary} mode="blocks" gasPrice={null} />
  <section class="explorer-card">
    {#if data.backfill}
      <div class="explorer-toolbar">
        <span>
          Indexing history from block {num(data.backfill.from)}.
          {#if data.backfill.indexedThrough !== null}Stored through
            <a href={'/block/' + data.backfill.indexedThrough}>
              #{num(data.backfill.indexedThrough)}
            </a>.{/if}
          {num(data.backfill.remainingBlocks)} historical blocks remaining.
        </span>
      </div>
    {/if}
    <div class="explorer-toolbar">
      <span>
        Total of <strong>{num(data.result.total)}</strong>
        {data.result.total === 1 ? 'block' : 'blocks'}
        {#if listed.length}<small class="range">
            Showing blocks between #{num(listed[listed.length - 1].number)} and #{num(
              listed[0].number,
            )}
          </small>{/if}
      </span>
      <div class="actions">
        <ListDownload items={listed} filename={'blocks-' + data.result.page} />
        <Pager
          page={data.result.page}
          pageSize={data.result.pageSize}
          total={data.result.total}
          path="/blocks"
        />
      </div>
    </div>
    {#if data.result.items.length}
      <div class="explorer-table-scroll">
        <table>
          <thead>
            <tr>
              <th scope="col">Block</th>
              <th scope="col">
                <button
                  class="explorer-text-button"
                  onclick={() => (absolute = !absolute)}
                  title="Switch between age and UTC timestamp"
                >
                  {absolute ? 'Date Time (UTC)' : 'Age'}
                </button>
              </th>
              <th scope="col">Txn</th><th scope="col">Fee Recipient</th>
              <th scope="col">Gas Used</th><th scope="col">Gas Limit</th><th
                scope="col"
                class="explorer-right"
              >
                Base Fee
              </th>
              {#if showBurn}<th class="explorer-right">Burnt Fees ({symbol})</th>{/if}
            </tr>
          </thead>
          <tbody>
            {#each data.result.items as block (block.hash)}
              <tr>
                <td><a href={'/block/' + block.number}>{block.number}</a>
                  {#if block.slotNumber != null && data.overview?.chainId === 1213}
                    <br/><small><a href={'https://popcornscan.popcateum.org/blocks/' + block.slotNumber}>Slot {block.slotNumber}</a></small>
                  {/if}
                </td>
                <td title={datetime(block.timestamp)}>
                  {absolute ? datetime(block.timestamp) : age(block.timestamp, data.now)}
                </td>
                <td>
                  <a href={'/block/' + block.number + '#transactions'}>
                    {num(block.transactionCount)}
                  </a>
                </td>
                <td>
                  <a class="explorer-code" href={'/address/' + block.miner} title={block.miner}>
                    {short(block.miner)}
                  </a><CopyButton value={block.miner} label="fee recipient address" />
                </td>
                <td>
                  {num(block.gasUsed)}
                  {#if block.gasLimit > 0}<small class="explorer-muted">
                      ({((block.gasUsed / block.gasLimit) * 100).toFixed(1)}%)
                    </small><span
                      class="gas-meter"
                      class:high={block.gasUsed / block.gasLimit >= 0.66}
                      class:full={block.gasUsed / block.gasLimit >= 0.9}
                      title="Gas utilization"
                    >
                      <i style:width={Math.min(100, (100 * block.gasUsed) / block.gasLimit) + '%'}
                      ></i>
                    </span>{/if}
                </td>
                <td>{num(block.gasLimit)}</td>
                <td class="explorer-right">
                  {block.baseFeePerGas === null ? '—' : units(block.baseFeePerGas, 9) + ' Gwei'}
                </td>
                {#if showBurn}<td class="explorer-right">
                    {block.baseFeePerGas === null || block.chargedGas == null
                      ? '—'
                      : units(String(BigInt(block.chargedGas) * BigInt(block.baseFeePerGas)), 18)}
                  </td>{/if}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else}
      <Empty
        title="No blocks on this page"
        body={data.result.total
          ? 'Use the page controls to browse indexed blocks.'
          : 'Blocks will appear here as the indexer synchronizes.'}
      />
    {/if}
    <ListFooter
      path="/blocks"
      page={data.result.page}
      pageSize={data.result.pageSize}
      total={data.result.total}
    />
  </section>
</Frame>

<style>
  .range {
    display: block;
    color: var(--muted);
    font-size: 0.78rem;
    margin-top: 2px;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 0.55rem;
    flex-wrap: wrap;
  }
  .gas-meter {
    display: block;
    width: 7rem;
    height: 2px;
    background: var(--line);
    margin-top: 4px;
    border-radius: 3px;
    overflow: hidden;
  }
  .gas-meter i {
    display: block;
    height: 100%;
    background: var(--blue);
  }
  .gas-meter.high i {
    background: #ef8b29;
  }
  .gas-meter.full i {
    background: var(--red);
  }
</style>
