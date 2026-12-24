<script lang="ts">
  import type { PageData } from './$types';
  import { onMount } from 'svelte';
  import { invalidate } from '$app/navigation';
  import { Fuel, Gauge, Zap } from '@lucide/svelte';
  import Frame from '#lib/more/ToolFrame.svelte';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import { short } from '#lib/format.ts';
  import { assetUnits } from '#lib/assets/format.ts';
  import { utc, gwei } from '#lib/explore/data.ts';
  import TimePlot from '#lib/explore/TimePlot.svelte';
  import GasHeatmap from '#lib/explore/GasHeatmap.svelte';
  import '#lib/explore/explore.css';
  let { data }: { data: PageData } = $props();
  const gas = $derived(data.result),
    quote = $derived(gas.quote);
  const speeds = [
    { name: 'Standard', color: '#00a186', icon: Fuel },
    { name: 'Fast', color: 'var(--chart-color, #0784c3)', icon: Gauge },
    { name: 'Rapid', color: '#db4660', icon: Zap },
  ];
  const history = $derived(
    gas.history.map((r) => ({
      time: r.time,
      values: [r.low, r.average, r.high].map((v) => Number(v) / 1e9),
    })),
  );
  let tab = $state('Gas Guzzlers'),
    limit = $state<number | undefined>(),
    auto = $state(true);
  let sender = $state(''), recipient = $state(''), amount = $state('1');
  let message = $state(''), busyEstimate = $state(false);
  async function simulate(event: SubmitEvent) {
    event.preventDefault();
    busyEstimate = true;
    limit = undefined;
    message = 'Estimating…';
    try {
      const [whole, fraction = ''] = amount.split('.');
      const wei = BigInt(whole + fraction.padEnd(18,'0')).toString();
      const res = await fetch('/gastracker/estimate?' + new URLSearchParams({from:sender,to:recipient,wei}));
      if (!res.ok) throw new Error();
      limit = (await res.json()).gas;
      message = 'Estimated at the latest block. You can adjust the gas limit below.';
    } catch {
      message = 'Estimate unavailable. Check the addresses, amount and sender balance, or enter a gas limit manually.';
    } finally { busyEstimate = false; }
  }
  let graph = $state('Heatmap');
  const estimate = (units: number, index: number) =>
    quote?.quotes
      ? assetUnits((BigInt(quote.quotes[index]) * BigInt(units)).toString(), 18) + ' ' + symbol
      : '—';
  function priority(value: string | undefined) {
    if (!value || gas.summary.base == null) return '—';
    const diff = BigInt(value) - BigInt(gas.summary.base);
    return gwei((diff > 0n ? diff : 0n).toString());
  }
  onMount(() => {
    let busy = false;
    const timer = setInterval(async () => {
      if (!auto || busy || document.hidden) return;
      busy = true;
      try {
        await invalidate('explore:gas');
      } finally {
        busy = false;
      }
    }, 30000);
    return () => clearInterval(timer);
  });
</script>

{#snippet actionTable(featured: boolean)}
  <div class="x-scroll">
    <table class="x-table estimates">
      <thead>
        <tr>
          <th>Action</th>{#if !featured}<th>Median Gas Used</th><th>
              Samples
            </th>{/if}{#each speeds as tier}<th>{tier.name}</th>{/each}
        </tr>
      </thead>
      <tbody>
        {#each featured ? gas.actions.slice(0, 4) : gas.actions as act}<tr>
            <td>{act.label}</td>
            {#if !featured}<td>{act.gas.toLocaleString('en-US')}</td><td>{act.count}</td>{/if}
            {#each speeds as _, i}<td>{estimate(act.gas, i)}</td>{/each}
          </tr>
        {:else}<tr>
            <td colspan={featured ? 4 : 6} class="x-state">
              No indexed action costs in the receipt sample.
            </td>
          </tr>{/each}
      </tbody>
    </table>
  </div>
{/snippet}
<Frame title={data.chainName + ' Gas Tracker'} sidebar={false}>
  <div class="explore">
    <div class="gas-grid">
      {#each speeds as s, i}
        <section class="x-panel speed">
          <h2><s.icon size={17} color={s.color} />{s.name}</h2>
          <strong>{gwei(quote?.quotes?.[i])} <small>Gwei</small></strong><span>
            Base · {gwei(gas.summary.base)} | Priority · {priority(quote?.quotes?.[i])}
          </span>
        </section>{/each}
    </div>
    <div class="x-grid gas-panels">
      <div class="gas-side">
        <section class="x-panel">
          <header class="x-head">
            <h2>Additional Info</h2>
            <label class="x-muted">
              <input type="checkbox" bind:checked={auto} /> Auto-refresh
            </label>
          </header>
          <div class="x-body gas-info">
            <div>
              <small>Last Block</small>{#if gas.summary.block != null}<a
                  href={'/block/' + gas.summary.block}
                >
                  {gas.summary.block.toLocaleString('en-US')}
                </a>{:else}—{/if}
            </div>
            <div>
              <small>Pending Queue</small><a href="/txsPending">
                {quote?.pending?.toLocaleString('en-US') ?? '—'}
              </a>
            </div>
            <div>
              <small title="Average transactions per block over the latest five indexed blocks">
                Avg Block Size
              </small>{gas.summary.txPerBlock ?? '—'} txns
            </div>
            <div>
              <small
                title="Gas used as a share of gas capacity over the latest five indexed blocks"
              >
                Avg. Utilization
              </small>{gas.summary.utilization ?? '—'}%
            </div>
          </div>
          <p class="gas-caption">
            {quote
              ? 'Last refreshed ' +
                utc(quote.time) +
                ' · ' +
                (quote.source === 'feeHistory' ? 'Recent fee percentiles' : 'Node gas price')
              : 'No recent gas oracle observation.'}
          </p>
        </section>
        <section class="x-panel">
          <header class="x-head">
            <h2>Featured Actions</h2>
            <small class="x-muted">Estimated fee in {symbol}</small>
          </header>
          {@render actionTable(true)}
        </section>
      </div>
      <section class="x-panel">
        <header class="x-head">
          <h2>{graph === 'Heatmap' ? 'Average Gas Prices' : 'Historical Gas Oracle Prices'}</h2>
          <div class="x-tabs" aria-label="Gas price charts">
            {#each ['Heatmap', 'Chart'] as option}<button
                class:active={graph === option}
                aria-pressed={graph === option}
                onclick={() => (graph = option)}
              >
                {option}
              </button>{/each}
          </div>
        </header>
        <div class="x-body">
          {#if graph === 'Heatmap'}
            {#if gas.summary.time != null}<GasHeatmap
                cells={gas.heat}
                end={gas.summary.time}
              />{:else}<p class="x-state">No indexed blocks.</p>{/if}
            <p class="gas-caption">Hourly average transaction gas prices over seven UTC days.</p>
          {:else}<TimePlot rows={history} series={speeds} unit="Gwei" />
            <p class="gas-caption">Observed oracle prices over the last 24 hours.</p>{/if}
        </div>
      </section>
    </div>
    <section class="x-panel">
      <header class="x-head">
        <div class="x-tabs">
          {#each ['Gas Guzzlers', 'Gas Spenders', 'Historical Gas Oracle Prices', 'Cost of Transaction Actions', 'Recent Block Prices', 'Gas Calculator'] as t}<button
              class:active={tab === t}
              aria-pressed={tab === t}
              onclick={() => (tab = t)}
            >
              {t}
            </button>{/each}
        </div>
      </header>
      {#if tab === 'Gas Calculator'}<div class="x-body">
          <form onsubmit={simulate} class="x-toolbar" oninput={() => { limit = undefined; message = ''; }}>
            <label>From <input required pattern={'0x[0-9a-fA-F]{40}'} placeholder="0x…" disabled={busyEstimate} bind:value={sender}/></label>
            <label>To <input required pattern={'0x[0-9a-fA-F]{40}'} placeholder="0x…" disabled={busyEstimate} bind:value={recipient}/></label>
            <label>Amount ({symbol}) <input required pattern={'[0-9]{1,60}([.][0-9]{1,18})?'} disabled={busyEstimate} bind:value={amount}/></label>
            <button type="submit" disabled={busyEstimate}>Estimate transfer</button>
          </form>
          <p aria-live="polite">{message}</p>
          <label class="x-toolbar">
            Gas limit <input type="number" min="0" max="4294967295" bind:value={limit} />
          </label>
          <div class="fees">
            {#each speeds as s, i}<div>
                <small>{s.name}</small><strong>
                  {quote?.quotes &&
                  limit != null &&
                  Number.isSafeInteger(limit) &&
                  limit >= 0 &&
                  limit <= 4294967295
                    ? assetUnits((BigInt(quote.quotes[i]) * BigInt(limit)).toString(), 18) +
                      ' ' +
                      symbol
                    : '—'}
                </strong>
              </div>{/each}
          </div>
        </div>
      {:else if tab === 'Cost of Transaction Actions'}{@render actionTable(false)}
        <p class="gas-caption">
          Estimates use the median gas consumed by each action within the latest 1,000 successful
          indexed transactions.
        </p>
      {:else if tab === 'Historical Gas Oracle Prices' || tab === 'Recent Block Prices'}<div
          class="x-scroll"
        >
          <table class="x-table">
            <thead>
              <tr>
                <th>Block</th><th>Time (UTC)</th><th>Low Gas Price</th><th>
                  Average Gas Price
                </th><th>High Gas Price</th>
              </tr>
            </thead><tbody>
              {#each tab === 'Recent Block Prices' ? gas.prices : gas.observations as r}<tr>
                  <td><a href={'/block/' + r.block}>{r.block}</a></td><td>{utc(r.time)}</td><td>
                    {gwei(r.low)} Gwei
                  </td><td>{gwei(r.average)} Gwei</td><td>{gwei(r.high)} Gwei</td>
                </tr>{:else}<tr>
                  <td colspan="5" class="x-state">No indexed gas prices.</td>
                </tr>{/each}
            </tbody>
          </table>
        </div>
      {:else}<div class="x-scroll">
          <table class="x-table">
            <thead>
              <tr>
                <th>Rank</th><th>Address</th><th>Fees Last 3hrs</th><th>Share (3hrs)</th><th>
                  Fees Last 24hrs
                </th><th> Share (24hrs) </th>
              </tr>
            </thead><tbody>
              {#each tab === 'Gas Guzzlers' ? gas.guzzlers : gas.spenders as row, i}<tr>
                  <td>{i + 1}</td><td>
                    <a href={'/address/' + row.address} title={row.address}>{short(row.address)}</a>
                  </td><td>{assetUnits(row.recent, 18)} {symbol}</td><td>
                    {row.share3 ?? '—'}%
                  </td><td>
                    {assetUnits(row.fee, 18)}
                    {symbol}
                  </td><td>
                    {row.share ?? '—'}%
                  </td>
                </tr>{:else}<tr>
                  <td class="x-state" colspan="6">
                    No indexed transactions with fee data in the last 24 hours.
                  </td>
                </tr>{/each}
            </tbody>
          </table>
        </div>{/if}
    </section>
  </div>
</Frame>

<style>
  .gas-side {
    display: grid;
    gap: 16px;
    min-width: 0;
  }
  .gas-caption {
    margin: 0;
    padding: 6px 16px 12px;
    font-size: 0.73rem;
    color: var(--muted);
  }
  .gas-panels :global(.estimates td),
  .gas-panels :global(.estimates th) {
    padding: 8px 10px;
    font-size: 0.77rem;
  }
  .gas-info {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .gas-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 16px;
  }
  .speed {
    text-align: center;
    padding: 20px 8px;
  }
  .speed h2 {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    font-size: 0.88rem;
  }
  .speed strong {
    display: block;
    font-size: clamp(1.15rem, 2.2vw, 1.85rem);
    margin: 0.5rem 0;
    font-weight: 560;
    letter-spacing: -0.035em;
    overflow-wrap: anywhere;
  }
  .speed strong small {
    font-size: 0.74em;
  }
  .speed span,
  .gas-info small,
  .fees small {
    font-size: 0.75rem;
    color: var(--muted);
  }
  .gas-info,
  .fees {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(125px, 1fr));
    gap: 12px;
  }
  .gas-info div,
  .fees div {
    display: grid;
    gap: 4px;
    font-size: 0.9rem;
  }
  .fees {
    margin-top: 15px;
  }
  @media (max-width: 550px) {
    .gas-grid {
      gap: 6px;
    }
    .speed {
      padding: 12px 3px;
    }
    .speed span {
      font-size: 0.62rem;
    }
  }
</style>
