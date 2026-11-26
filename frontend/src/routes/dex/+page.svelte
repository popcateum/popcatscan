<script lang="ts">
  import { page } from '$app/state';
  import type { PageData } from './$types';
  import Frame from '#lib/more/ToolFrame.svelte';
  import { short } from '#lib/format.ts';
  import { assetUnits } from '#lib/assets/format.ts';
  import { href, utc } from '#lib/explore/data.ts';
  import ListDownload from '#lib/detail/ListDownload.svelte';
  import type { PoolRow } from '#lib/explore/data.ts';
  import PageLinks from '#lib/explore/PageLinks.svelte';
  import '#lib/explore/explore.css';
  let { data }: { data: PageData } = $props();
  const items = $derived(data.result),
    pairs = $derived(page.url.searchParams.get('tab') === 'pairs');
  const query = $derived(page.url.searchParams.get('q') ?? ''),
    protocol = $derived(page.url.searchParams.get('protocol') ?? 'all');
  const link = (c: Record<string, string | null>) =>
    href('/dex', page.url.searchParams, { page: null, ...c });
  const fee = $derived(page.url.searchParams.get('fee') ?? '');
  const csv = $derived(
    items.rows.map(({ amounts, ...r }) => ({
      ...r,
      ...(!pairs && { poolDelta0Raw: amounts?.[0], poolDelta1Raw: amounts?.[1] }),
    })),
  );
  function legs(row: PoolRow) {
    if (!row.amounts) return null;
    const values = row.amounts.map(BigInt);
    const input = values.findIndex((n) => n > 0n),
      out = values.findIndex((n) => n < 0n);
    if (input < 0 || out < 0) return null;
    const labels = [row.symbol0 || 'Token 0', row.symbol1 || 'Token 1'];
    const d = [row.decimals0, row.decimals1];
    const label = (i: number) =>
      assetUnits((values[i] < 0n ? -values[i] : values[i]).toString(), d[i]) +
      ' ' +
      labels[i] +
      (d[i] == null ? ' (raw)' : '');
    let rate = '—';
    if (d[input] != null && d[out] != null) {
      const n = -values[out] * 10n ** BigInt(d[input]!);
      const denominator = values[input] * 10n ** BigInt(d[out]!);
      const precision = Math.max(0, denominator.toString().length - n.toString().length) + 6;
      rate =
        assetUnits(((n * 10n ** BigInt(precision)) / denominator).toString(), precision) +
        ' ' +
        labels[out] +
        '/' +
        labels[input];
    }
    return { in: label(input), out: label(out), rate };
  }
</script>

<Frame title="DEX Tracker" sidebar={false}>
  <div class="explore">
    <nav class="x-tabs" aria-label="DEX Tracker views">
      <a class:active={!pairs} href={link({ tab: null })}>Transactions</a><a
        class:active={pairs}
        href={link({ tab: 'pairs' })}
      >
        Trading Pairs
      </a>
    </nav>
    <section class="x-panel">
      <header class="x-head">
        <div>
          <h2>{pairs ? 'Trading Pairs' : 'Latest DEX Transactions'}</h2>
          <p class="x-notes">
            {items.count.toLocaleString('en-US')} matching {pairs ? 'pools' : 'swap events'}
          </p>
        </div>
        <form class="x-toolbar" method="GET">
          {#if pairs}<input type="hidden" name="tab" value="pairs" />{/if}<select
            aria-label="Swap protocol"
            name="protocol"
            value={protocol}
          >
            <option value="all">All protocols</option><option value="v2">
              V2 compatible
            </option><option value="v3">V3 compatible</option>
          </select>
          <select name="fee" aria-label="V3 fee tier" value={fee}>
            <option value="">All fee tiers</option>{#each [100, 500, 3000, 10000] as value}<option
                value={String(value)}
              >
                V3 · {value / 10_000}%
              </option>{/each}
          </select>
          <input
            aria-label="Pool, token address or symbol"
            type="search"
            name="q"
            placeholder="Pool, token address or symbol"
            maxlength="256"
            value={query}
          /><button class="x-btn">Find</button>{#if query || fee || protocol !== 'all'}<a
              class="x-link"
              href={pairs ? '?tab=pairs' : '/dex'}
            >
              Reset
            </a>{/if}
        </form>
      </header>
      <div class="x-scroll">
        <table class="x-table">
          <thead>
            {#if pairs}<tr>
                <th>Liquidity Pair</th><th>Pool</th><th>Protocol</th><th>V3 Fee</th><th>
                  Swaps (24h)
                </th><th> Total Swaps </th><th>Pair Created</th>
              </tr>{:else}<tr>
                <th>Transaction Hash</th><th>Block</th><th>Time (UTC)</th><th>Action</th><th>
                  Liquidity Pair
                </th><th>Token Amount (Out)</th><th>Token Amount (In)</th><th>Swapped Rate</th><th>
                  Recipient
                </th><th>DEX Protocol</th>
              </tr>{/if}
          </thead><tbody>
            {#each items.rows as row}
              {#snippet pair()}
                {#if row.token0 && row.token1}<a href={'/token/' + row.token0} title={row.token0}>
                    {row.symbol0 || short(row.token0, 4)}
                  </a>
                  /
                  <a href={'/token/' + row.token1} title={row.token1}>
                    {row.symbol1 || short(row.token1, 4)}
                  </a>{:else}<a href={'/address/' + row.pool}>{short(row.pool)}</a>{/if}{/snippet}
              {#if pairs}<tr>
                  <td>{@render pair()}</td><td>
                    <a href={'/address/' + row.pool} title={row.pool}>{short(row.pool)}</a>
                  </td><td>{row.proto.toUpperCase()}</td><td>
                    {row.fee == null ? '—' : row.fee / 10000 + '%'}
                  </td><td>{row.today}</td><td>
                    <a href={link({ tab: null, q: row.pool })}>{row.swaps}</a>
                  </td><td>
                    {#if row.created != null}<a href={'/block/' + row.created}>
                        {row.created.toLocaleString('en-US')}
                      </a>{:else}—{/if}
                  </td>
                </tr>
              {:else}{@const swap = legs(row)}<tr>
                  <td><a href={'/tx/' + row.tx} title={row.tx}>{short(row.tx ?? '')}</a></td>
                  <td>
                    <a href={'/block/' + row.block}>{row.block?.toLocaleString('en-US')}</a>
                  </td><td>{utc(row.time!)}</td><td>Swap</td><td>{@render pair()}</td>
                  <td>{swap?.out ?? '—'}</td><td>{swap?.in ?? '—'}</td><td>
                    {swap?.rate ?? '—'}
                  </td><td>
                    <a href={'/address/' + row.recipient} title={row.recipient}>
                      {short(row.recipient ?? '')}
                    </a>
                  </td><td>{row.proto.toUpperCase()}</td>
                </tr>{/if}
            {:else}<tr>
                <td colspan={pairs ? 7 : 10} class="x-state">
                  No matching {pairs ? 'liquidity pools' : 'swap events'} in the indexed receipts.
                </td>
              </tr>{/each}
          </tbody>
        </table>
      </div>
      <PageLinks page={items.page} count={items.count} />
    </section>
    <div class="downloads">
      <ListDownload
        items={csv}
        filename={pairs ? 'dex-trading-pairs' : 'dex-transactions'}
      /><a href="/exportData?type=dextracker">CSV Export</a>
    </div>
    <p class="x-notes">
      Coverage includes V2 and V3 compatible swap and pool-creation events from canonical
      transaction receipts. Swap rates use token quantities and published decimal precision.{#if items.pending}
        {items.pending.toLocaleString('en-US')} transaction-bearing blocks await receipt indexing.{/if}
    </p>
  </div>
</Frame>

<style>
  .downloads {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 12px;
    font-size: 0.8rem;
  }
</style>
