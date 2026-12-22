<script lang="ts">
  import '#lib/resources/resources.css';
  import { ChevronRight } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import HistoryChart from '#lib/HistoryChart.svelte';
  import { count } from '#lib/format.ts';
  import { dayOptions, indexedPeriod } from '#lib/resources/data.ts';
  import { charts, chartSeries } from '#lib/resources/charts.ts';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  const stats = $derived(data.stats);
  const sections = [
    ['overview-stats', 'Overview Stats'],
    ['blockchain-data', 'Blockchain Data'],
    ['network-data', 'Network Data'],
    ['daily-activity', 'Daily Activity'],
  ];
  let visible = $state('overview-stats');
  onMount(() => {
    const panels = sections.map(([id]) => [id, document.getElementById('section-' + id)] as const);
    const update = () => {
      for (const [id, panel] of panels) {
        if (panel && panel.getBoundingClientRect().top <= 100) visible = id;
      }
      if (panels[0][1] && panels[0][1].getBoundingClientRect().top > 100) visible = panels[0][0];
    };
    update();
    window.addEventListener('scroll', update, { passive: true });
    return () => window.removeEventListener('scroll', update);
  });
</script>

<svelte:head><title>Charts &amp; Statistics | PopcatScan</title></svelte:head>
<div class="resources container">
  <div class="heading ruled">
    <h1>{data.chainName} Charts &amp; Statistics</h1>
    <nav class="switch" aria-label="Chart period">
      {#each dayOptions as days}<a
          href={'/charts?days=' + days}
          class:selected={stats.days === days}
          aria-current={stats.days === days ? 'page' : undefined}
        >
          {days}D
        </a>{/each}
    </nav>
  </div>
  <div class="resource-layout">
    <aside class="side">
      <nav aria-label="Chart sections">
        {#each sections as [id, label]}<a
            href={'#section-' + id}
            aria-current={visible === id ? 'location' : undefined}
          >
            {label}
          </a>{/each}
      </nav>
    </aside>
    <div class="sections">
      <section id="section-overview-stats">
        <h2>Overview Stats</h2>
        <div class="overview-grid">
          {#each [['Transactions', stats.totalTransactions], ['Blocks', stats.totalBlocks], ['Active senders', stats.activeSenders], ['Active recipients', stats.activeRecipients]] as [name, value]}<div
              class="panel stat"
            >
              <span>{name} ({stats.days}D)</span><strong>{count(Number(value))}</strong>
            </div>{/each}
        </div>
        <p class="period">{indexedPeriod(stats)}</p>
      </section>
      {#each [['blockchain-data', 'Blockchain Data'], ['network-data', 'Network Data']] as [id, label]}
        <section id={'section-' + id}>
          <h2>{label}</h2>
          <div class="grid chart-grid">
            {#each charts.filter( (c) => (id === 'network-data' ? c.slug === 'gasused' : c.slug !== 'gasused') ) as chart}
              <article class="panel chart-card">
                <h3>{chart.title} Chart <span>({stats.days}D)</span></h3>
                <HistoryChart history={chartSeries(stats.history, chart.slug)} label={chart.unit} />
                <a
                  href={'/chart/' + chart.slug + '?days=' + stats.days}
                  aria-label={'View ' + chart.title + ' chart'}
                >
                  View <ChevronRight size={12} />
                </a>
              </article>
            {/each}
          </div>
        </section>
      {/each}
      <section id="section-daily-activity">
        <h2>Network Activity by UTC Day</h2>
        <div class="panel scroll">
          <table>
            <thead>
              <tr>
                <th>Date</th><th>Transactions</th><th>Blocks</th><th>ERC-20 transfers</th><th>
                  NFT transfers
                </th><th>Gas used</th>
              </tr>
            </thead>
            <tbody>
              {#each [...stats.history].reverse() as d (d.date)}
                <tr>
                  <td>{d.date}</td><td>{count(d.transactions)}</td><td>{count(d.blocks)}</td><td>
                    {count(d.tokenTransfers - d.nftTransfers)}
                  </td><td>{count(d.nftTransfers)}</td><td>
                    {BigInt(d.gasUsed).toLocaleString('en-US')}
                  </td>
                </tr>
              {:else}<tr><td colspan="6">No indexed activity yet.</td></tr>{/each}
            </tbody>
          </table>
        </div>
        <a class="all-stats" href="/topstat">Top Statistics <ChevronRight size={12} /></a>
      </section>
    </div>
  </div>
</div>

<style>
  .sections {
    min-width: 0;
  }
  .sections section {
    scroll-margin-top: 5.5rem;
  }
  .sections section + section {
    border-top: 1px solid var(--line);
    margin-top: 24px;
    padding-top: 22px;
  }
  .sections h2 {
    margin-bottom: 12px;
  }
  .overview-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 5px;
  }
  .stat {
    padding: 13px 15px;
  }
  .stat span {
    font-size: 0.67rem;
    text-transform: uppercase;
    color: var(--muted);
    display: block;
  }
  .stat strong {
    display: block;
    margin-top: 3px;
    font-weight: 560;
    font-size: 1.02rem;
  }
  .period {
    margin-top: 8px;
    font-size: 0.75rem;
    color: var(--muted);
  }
  .chart-card {
    padding: 15px 17px 10px;
  }
  .chart-card h3 {
    font-size: 0.9rem;
    font-weight: 540;
    margin-bottom: 15px;
  }
  .chart-card h3 span {
    font-weight: 400;
    color: var(--muted);
  }
  .chart-card a,
  .all-stats {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding-top: 8px;
    gap: 3px;
    font-size: 0.8rem;
  }
  @media (max-width: 650px) {
    .overview-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  :global(:where([data-design='popcateum'])) {
    .overview-grid {
      gap: 0.8rem;
    }
  }
</style>
