<script lang="ts">
  import './resources.css';
  import { ArrowRight, Trophy } from '@lucide/svelte';
  import RankTable from './RankTable.svelte';
  import {
    boards,
    rankingDays,
    rankingSections,
    indexedPeriod,
    type Statistics,
    type Board,
    type RankingSection,
  } from './data';
  import { count, short } from '#lib/format.ts';
  let {
    stats,
    mode,
    selected = 'senders',
    section = 'Overview',
  }: {
    stats: Statistics;
    mode: 'topstat' | 'leaderboard';
    selected?: Board['key'];
    section?: RankingSection;
  } = $props();
  const board = $derived(boards.find((b) => b.key === selected) ?? boards[0]);
  const title = $derived(mode === 'topstat' ? 'Top Statistics' : 'Leaderboard');
  const groups: Record<Exclude<RankingSection, 'Overview'>, Board[]> = {
    Transactions: [boards[0], boards[1]],
    Tokens: [boards[3]],
    Network: [boards[2]],
  };
  const labels = {
    senders: 'Senders',
    receivers: 'Recipients',
    producers: 'Producers',
    contracts: 'Contracts',
  };
  function topUrl(days: number, group: RankingSection) {
    return (
      '/topstat?days=' + days + (group === 'Overview' ? '' : '&section=' + group.toLowerCase())
    );
  }
  function ranksUrl(days: number, key: Board['key']) {
    return '/leaderboard?days=' + days + '&board=' + key;
  }
</script>

<svelte:head><title>{title} | PopcatScan</title></svelte:head>
<div class="resources container">
  <div class="heading ruled"><h1>{title}</h1></div>
  <nav
    class="tabs"
    aria-label={mode === 'topstat' ? 'Statistics category' : 'Leaderboard category'}
  >
    {#if mode === 'topstat'}
      {#each rankingSections as group}<a
          class:active={section === group}
          aria-current={section === group ? 'page' : undefined}
          href={topUrl(stats.days, group)}
        >
          {group}
        </a>{/each}
    {:else}
      {#each boards as b}<a
          class:active={b.key === selected}
          aria-current={b.key === selected ? 'page' : undefined}
          href={ranksUrl(stats.days, b.key)}
        >
          {labels[b.key]}
        </a>{/each}
    {/if}
  </nav>
  <div class="panel rankings">
    <div class="section-head">
      <nav class="switch" aria-label="Ranking period">
        {#each rankingDays as d}<a
            class:selected={stats.days === d}
            aria-current={stats.days === d ? 'page' : undefined}
            href={mode === 'topstat' ? topUrl(d, section) : ranksUrl(d, selected)}
          >
            {d === 1 ? '24 Hours' : d + ' Days'}
          </a>{/each}
      </nav>
      <p class="sub">{indexedPeriod(stats)}</p>
    </div>
    {#if mode === 'leaderboard'}
      <header class="section-head">
        <h2>{board.title}</h2>
        <span class="sub">Top 10 by {board.countLabel.toLowerCase()}</span>
      </header>
      <RankTable {board} rows={stats[board.key]} />
    {:else if section === 'Overview'}
      <div class="stats-grid">
        {#each Object.entries(groups) as [name, group]}
          <section class="summary-card">
            <header>
              <h2>{name}</h2>
              <a href={topUrl(stats.days, name as RankingSection)}>
                View Top 10 <ArrowRight size={12} />
              </a>
            </header>
            {#each group as b}
              {@const best = stats[b.key][0]}
              <div class="leader">
                <div><span>{b.title}</span><span>{b.countLabel}</span></div>
                {#if best}<div>
                    <a
                      href={(b.key === 'contracts' ? '/token/' : '/address/') + best.address}
                      title={best.address}
                    >
                      {short(best.address, 5)}
                    </a><strong>{count(best.count)}</strong>
                  </div>
                {:else}<p class="sub">No indexed activity in this period.</p>{/if}
              </div>
            {/each}
          </section>
        {/each}
      </div>
      <dl class="summary-totals">
        {#each [['Indexed blocks', stats.totalBlocks], ['Transactions', stats.totalTransactions], ['Active senders', stats.activeSenders], ['Active recipients', stats.activeRecipients]] as [name, value]}<div>
            <dt>{name}</dt>
            <dd>{count(Number(value))}</dd>
          </div>{/each}
      </dl>
    {:else}
      <div class="category-grid">
        {#each groups[section] as b}<section class="category">
            <header class="section-head">
              <h2>{b.title}</h2>
              <Trophy size={15} aria-hidden="true" />
            </header>
            <RankTable board={b} rows={stats[b.key]} />
            <a class="card-link" href={ranksUrl(stats.days, b.key)}>
              View leaderboard <ArrowRight size={12} />
            </a>
          </section>{/each}
      </div>
    {/if}
  </div>
  {#if mode === 'topstat' && section === 'Overview'}<a
      class="more"
      href={ranksUrl(stats.days, 'senders')}
    >
      View leaderboard <ArrowRight size={13} />
    </a>{/if}
</div>

<style>
  .stats-grid,
  .category-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 280px), 1fr));
    gap: 16px;
    padding: 18px;
  }
  .stats-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    column-gap: 24px;
    row-gap: 12px;
    padding-top: 0;
  }
  .rankings > .section-head:first-child {
    border: 0;
    padding: 16px;
  }
  .rankings .switch {
    border: 0;
    background: transparent;
    padding: 0;
    gap: 6px;
    flex-wrap: wrap;
  }
  .rankings .switch a {
    background: var(--tint);
    color: var(--ink);
    font-weight: 550;
  }
  .rankings .switch a.selected {
    background: var(--button-color, #0875be);
    color: white;
  }
  .summary-card,
  .category {
    min-width: 0;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 10px);
    overflow: hidden;
  }
  .summary-card header {
    background: var(--tint);
    padding: 14px 16px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    border-bottom: 1px solid var(--line);
  }
  .summary-card header a,
  .more {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 0.77rem;
  }
  .leader {
    padding: 15px 16px;
  }
  .leader + .leader {
    border-top: 1px solid var(--line);
  }
  .leader div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: 0.86rem;
  }
  .leader span {
    color: var(--muted);
    font-size: 0.74rem;
  }
  .leader strong {
    font-weight: 550;
  }
  .leader div + div {
    margin-top: 4px;
  }
  .summary-totals {
    display: flex;
    flex-wrap: wrap;
    gap: 1.5rem;
    padding: 14px 18px;
    border-top: 1px solid var(--line);
    margin: 0;
  }
  dt {
    font-size: 0.74rem;
    color: var(--muted);
  }
  dd {
    font-size: 0.91rem;
    font-weight: 550;
    margin: 3px 0 0;
  }
  .category-grid {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 450px), 1fr));
  }
  .more {
    margin-top: 15px;
  }
  @media (max-width: 760px) {
    .stats-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
