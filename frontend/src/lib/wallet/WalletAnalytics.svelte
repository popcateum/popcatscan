<script lang="ts">
  import type { WalletAnalytics } from './types';
  import { num, units } from '#lib/detail/format.ts';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import ChartTooltip from '#lib/charts/ChartTooltip.svelte';
  import { ChartInspection } from '#lib/charts/inspection.svelte.ts';
  import Empty from '#lib/detail/Empty.svelte';

  let { stats }: { stats: WalletAnalytics } = $props();
  const months = $derived.by(() => {
    const grouped = new Map<string, { month: string; sent: number; received: number }>();
    for (const day of stats.history) {
      const month = day.date.slice(0, 7);
      const entry = grouped.get(month) ?? { month, sent: 0, received: 0 };
      entry.sent += day.sent;
      entry.received += day.received;
      grouped.set(month, entry);
    }
    return Array.from(grouped.values()).sort((a, b) => a.month.localeCompare(b.month));
  });
  let sent = $state(true),
    received = $state(true);
  const inspection = new ChartInspection<(typeof months)[number]>();
  const peak = $derived(
    Math.max(1, ...months.map((v) => Math.max(sent ? v.sent : 0, received ? v.received : 0))),
  );
  function amounts(item: (typeof months)[number]) {
    return [
      ...(sent ? ['Sent · ' + num(item.sent)] : []),
      ...(received ? ['Received · ' + num(item.received)] : []),
    ];
  }
</script>

<section class="explorer-card insights" aria-label="Address analytics">
  <h2 class="explorer-card-heading">Transaction analytics</h2>
  <dl class="totals">
    <div>
      <dt>Sent</dt>
      <dd>{num(stats.sentCount)} transactions</dd>
      <small>{units(stats.sentValue, 18)} {symbol} transferred</small>
    </div>
    <div>
      <dt>Received</dt>
      <dd>{num(stats.receivedCount)} transactions</dd>
      <small>{units(stats.receivedValue, 18)} {symbol} transferred</small>
    </div>
    <div>
      <dt>Execution fees paid</dt>
      <dd>{stats.feesPaid === null ? 'Unavailable' : units(stats.feesPaid, 18) + ' ' + symbol}</dd>
      <small>{num(stats.failedCount)} failed · {num(stats.selfCount)} self-transfers</small>
    </div>
  </dl>
  {#if months.length}
    <div class="history">
      <div class="chart-heading">
        <h3>Transactions by active month</h3>
        <div class="legend" role="group" aria-label="Transaction series">
          <button
            type="button"
            aria-pressed={sent}
            disabled={!received}
            onclick={() => {
              sent = !sent;
              inspection.clear();
            }}
          >
            Sent
          </button>
          <button
            type="button"
            aria-pressed={received}
            disabled={!sent}
            onclick={() => {
              received = !received;
              inspection.clear();
            }}
          >
            Received
          </button>
        </div>
      </div>
      <div class="chart-scroll">
        <div class="columns" style:min-width={Math.min(10000, months.length * 48) + 'px'}>
          {#each months as item (item.month)}
            <button
              type="button"
              class="column"
              class:active={inspection.active?.value.month === item.month}
              aria-label={item.month + ' UTC, ' + amounts(item).join(', ')}
              use:inspection.mark={item}
            >
              <span class="bars">
                {#if sent}<i style:height={(item.sent / peak) * 100 + '%'}></i>{/if}
                {#if received}<i class="received" style:height={(item.received / peak) * 100 + '%'}
                  ></i>{/if}
              </span>
              <span>{item.month}</span><small>
                {[
                  ...(sent ? [num(item.sent)] : []),
                  ...(received ? [num(item.received)] : []),
                ].join(' / ')}
              </small>
            </button>
          {/each}
        </div>
      </div>
      {#if inspection.active}
        <ChartTooltip
          at={inspection.active}
          heading={inspection.active.value.month + ' UTC'}
          lines={amounts(inspection.active.value)}
          ondismiss={inspection.clear}
        />
      {/if}
    </div>
  {:else}<Empty title="No indexed transaction activity" />{/if}
  <p class="scope">
    Indexed direct transactions, grouped in UTC. Transfer amounts include successful transactions.
    Self-transfers appear in both directions.
  </p>
</section>

<style>
  .totals {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    margin: 0;
    padding: 1.3rem;
    gap: 1.3rem;
  }
  dt,
  small,
  .scope,
  .legend {
    color: var(--muted);
    font-size: 0.77rem;
  }
  dd {
    margin: 0.2rem 0 0.12rem;
    font-size: 1.05rem;
    font-weight: 610;
    overflow-wrap: anywhere;
  }
  .history,
  .scope {
    padding: 1.15rem 1.3rem;
    border-top: 1px solid var(--line);
  }
  h3 {
    font-size: 0.9rem;
    font-weight: 600;
  }
  .chart-heading,
  .legend {
    display: flex;
    align-items: center;
    gap: 1rem;
    flex-wrap: wrap;
  }
  .chart-heading {
    justify-content: space-between;
    margin-bottom: 1rem;
  }
  .legend button,
  .column {
    background: transparent;
    border: 0;
    color: inherit;
    padding: 0;
    font: inherit;
  }
  .legend button[aria-pressed='false'] {
    opacity: 0.55;
    text-decoration: line-through;
  }
  .legend button:disabled {
    cursor: default;
  }
  .column.active {
    background: var(--tint);
  }
  .column:focus-visible {
    outline-offset: -2px;
  }
  .legend button::before {
    content: '';
    display: inline-block;
    width: 0.55rem;
    height: 0.55rem;
    border-radius: 0.125rem;
    margin-right: 0.35rem;
    background: var(--blue);
  }
  .legend button:last-child::before,
  .bars i.received {
    background: var(--green);
  }
  .chart-scroll {
    overflow-x: auto;
  }
  .columns {
    display: flex;
    gap: 7px;
  }
  .column {
    flex: 1;
    text-align: center;
    min-width: 0;
  }
  .column > span:not(.bars),
  .column small {
    display: block;
    font-size: 0.68rem;
  }
  .bars {
    display: flex;
    align-items: flex-end;
    justify-content: center;
    gap: 2px;
    height: 90px;
    border-bottom: 1px solid var(--line);
    margin-bottom: 0.25rem;
    background: repeating-linear-gradient(
      to top,
      transparent 0 28px,
      var(--line) 29px,
      transparent 30px
    );
  }
  .bars i {
    display: block;
    width: 25%;
    max-width: 34px;
    background: var(--blue);
    border-radius: 3px 3px 0 0;
  }
  @media (max-width: 650px) {
    .totals {
      grid-template-columns: 1fr;
      gap: 0.85rem;
    }
  }
</style>
