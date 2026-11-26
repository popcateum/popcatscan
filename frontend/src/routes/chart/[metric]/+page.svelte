<script lang="ts">
  import { Download, ChevronRight } from '@lucide/svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import HistoryChart from '#lib/HistoryChart.svelte';
  import '#lib/resources/resources.css';
  import { chartSeries, chartValue } from '#lib/resources/charts.ts';
  import { dayLabel, dayOptions, indexedPeriod } from '#lib/resources/data.ts';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  const chart = $derived(data.chart);
  const stats = $derived(data.stats);
  const preset = $derived(
    dayOptions.find((d) => String(d) === page.url.searchParams.get('days')) ?? 30,
  );
  const resetPath = $derived('/chart/' + chart.slug + '?days=' + preset);
  function zoom(from: string, to: string) {
    void goto(resetPath + '&' + new URLSearchParams({ from, to }), { reset: false });
  }
  const rows = $derived(
    stats.history.map((d) => ({ date: d.date, value: BigInt(chartValue(d, chart.slug)) })),
  );
  const high = $derived(
    rows.reduce<(typeof rows)[number] | undefined>(
      (best, row) => (!best || row.value > best.value ? row : best),
      undefined,
    ),
  );
  const low = $derived(
    rows.reduce<(typeof rows)[number] | undefined>(
      (best, row) => (!best || row.value < best.value ? row : best),
      undefined,
    ),
  );
  const csv = $derived(
    'data:text/csv;charset=utf-8,' +
      encodeURIComponent(
        ['Date (UTC),' + chart.unit, ...rows.map((d) => d.date + ',' + d.value)].join('\r\n'),
      ),
  );
</script>

<svelte:head><title>{chart.title} Chart | PopcatScan</title></svelte:head>
<div class="resources container">
  <div class="heading ruled">
    <h1>{chart.title} Chart</h1>
    <nav class="crumb" aria-label="Breadcrumb">
      <a href={'/charts?days=' + stats.days}>Charts &amp; Stats</a>
      <ChevronRight size={12} />
      {chart.title}
    </nav>
  </div>
  <section class="panel">
    <div class="section-head">
      <h2>{data.chainName} {chart.title} Chart</h2>
      <nav class="switch" aria-label="Chart period">
        {#each dayOptions as d}<a
            class:selected={!data.from && !data.to && stats.days === d}
            aria-current={!data.from && !data.to && stats.days === d ? 'page' : undefined}
            href={'/chart/' + chart.slug + '?days=' + d}
          >
            {d}D
          </a>{/each}
      </nav>
    </div>
    <form class="range" method="GET" action={'/chart/' + chart.slug}>
      <label>
        From <input
          name="from"
          type="date"
          min="1970-01-01"
          value={data.from || rows[0]?.date || ''}
          required
        />
      </label>
      <label>
        To <input
          name="to"
          type="date"
          min="1970-01-01"
          value={data.to || rows.at(-1)?.date || ''}
          required
        />
      </label>
      <button class="action">Apply</button>
      {#if data.from || data.to}<a href={resetPath}>Reset zoom</a>{/if}
      {#if data.rangeError}<span role="alert">
          {data.rangeError} Showing the default period.
        </span>{/if}
    </form>
    <div class="plot">
      {#key stats.history}
        <HistoryChart
          history={chartSeries(stats.history, chart.slug)}
          large
          label={chart.unit}
          onzoom={zoom}
        />
      {/key}
      {#if stats.history.length > 1}<small>Drag across dates to zoom in.</small>{/if}
    </div>
    <div class="chart-footer">
      <span>
        {stats.history.length ? indexedPeriod(stats) : 'No indexed data in this period.'}
      </span><a href={csv} download={'popcatscan-' + chart.slug + '-' + stats.days + 'd.csv'}>
        <Download size={14} /> CSV Data
      </a>
    </div>
  </section>
  <div class="notes">
    <section class="panel">
      <h2>About</h2>
      <p>{chart.about}</p>
    </section>
    {#each [['Highest', high], ['Lowest', low]] as [label, result]}{#if typeof result === 'object' && result}<section
          class="panel"
        >
          <h2>{label} daily value</h2>
          <p>
            <strong>{result.value.toLocaleString('en-US')}</strong>
            {chart.unit.toLowerCase()} on {dayLabel(result.date)} (UTC)
          </p>
        </section>{/if}{/each}
  </div>
  <a class="back" href={'/charts?days=' + stats.days}>View all charts</a>
</div>

<style>
  .range {
    padding: 12px 18px 0;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 14px;
    color: var(--muted);
    font-size: 0.8rem;
  }
  .range input {
    margin-left: 4px;
  }
  .range span {
    color: var(--red);
  }

  .plot {
    padding: 24px 18px;
  }
  .plot small {
    display: block;
    margin-top: 0.6rem;
    text-align: center;
    color: var(--muted);
  }
  .chart-footer {
    border-top: 1px solid var(--line);
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    padding: 12px 18px;
    gap: 10px;
    color: var(--muted);
    font-size: 0.8rem;
  }
  .chart-footer a {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .notes {
    display: grid;
    grid-template-columns: 2fr 1fr 1fr;
    gap: 16px;
    margin-top: 16px;
  }
  .notes section {
    padding: 15px 18px;
  }
  .notes h2 {
    font-size: 0.92rem;
    margin-bottom: 6px;
  }
  .notes p {
    font-size: 0.85rem;
    color: var(--muted);
  }
  .back {
    display: inline-block;
    font-size: 0.85rem;
    margin-top: 14px;
  }
  @media (max-width: 750px) {
    .notes {
      grid-template-columns: 1fr;
    }
  }
</style>
