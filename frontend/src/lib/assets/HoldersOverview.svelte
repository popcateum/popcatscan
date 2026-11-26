<script lang="ts">
  import { ChartNoAxesColumn, ChartPie, List } from '@lucide/svelte';
  import { count } from '#lib/format.ts';
  import ChartTooltip from '#lib/charts/ChartTooltip.svelte';
  import { ChartInspection } from '#lib/charts/inspection.svelte.ts';
  import HelpTooltip from '#lib/detail/HelpTooltip.svelte';
  import { assetUnits } from './format';
  import type { Asset } from './types';

  let { asset }: { asset: Asset } = $props();
  const data = $derived(asset.holdersOverview);
  const decimals = $derived(asset.standard === 'ERC-20' ? asset.decimals : 0);
  const unit = $derived(
    asset.standard !== 'ERC-20'
      ? 'items'
      : decimals === null
        ? 'base units'
        : asset.symbol || 'tokens',
  );
  const panels = [
    'Holder Concentration',
    'Tier Distribution',
    'Wallet Depth by Threshold',
  ] as const;
  type Panel = (typeof panels)[number];
  const charts = $state<Record<Panel, boolean>>({
    'Holder Concentration': true,
    'Tier Distribution': false,
    'Wallet Depth by Threshold': true,
  });
  const palette = ['#004fee', '#37d1fe', '#ff7c62', '#5e93ff', '#a967ff', '#bfc7d0'];
  const tierNames = ['Whale', 'Shark', 'Dolphin', 'Fish', 'Crab', 'Shrimp'];
  const tierIcons = ['🐋', '🦈', '🐬', '🐟', '🦀', '🦐'];
  const compact = new Intl.NumberFormat('en-US', { notation: 'compact', maximumFractionDigits: 2 });
  const percentFormat = new Intl.NumberFormat('en-US', {
    maximumFractionDigits: 2,
    minimumFractionDigits: 2,
  });
  type HolderMark = { heading: string; lines: string[]; cohort?: number };
  const inspection = new ChartInspection<HolderMark>();
  const active = $derived(inspection.active?.value.cohort);

  function arc(start: number, end: number) {
    const polar = (percent: number) => {
      const angle = (percent * Math.PI) / 50;
      return 50 + 44 * Math.sin(angle) + ' ' + (50 - 44 * Math.cos(angle));
    };
    const mid = (start + end) / 2;
    return 'M' + polar(start) + ' A44 44 0 0 1 ' + polar(mid) + ' A44 44 0 0 1 ' + polar(end);
  }
  function share(part: string | bigint | number, total: string | number) {
    return Number(total) > 0 ? (Number(part) / Number(total)) * 100 : 0;
  }

  function percent(value: number) {
    if (value > 0 && value < 0.01) return '< 0.01%';
    return percentFormat.format(value) + '%';
  }

  function compactQuantity(quantity: string) {
    const raw = BigInt(quantity);
    const scale = 10n ** BigInt(decimals ?? 0);
    const amount = Number(raw) / Number(scale);
    if (amount > 0 && amount < 0.0001) return '< 0.0001';
    if (amount >= 1e15) return amount.toExponential(2);
    return amount >= 10000
      ? compact.format(amount)
      : amount.toLocaleString('en-US', { maximumFractionDigits: 4 });
  }

  const cohorts = $derived.by(() => {
    let startRank = 1;
    let cumulative = 0n;
    return (data?.cohorts ?? []).map((group, i) => {
      const label =
        group.maxRank === null ? 'Outside 100' : 'Top ' + startRank + '–' + group.maxRank;
      const start = share(cumulative, data!.totalQuantity);
      cumulative += BigInt(group.quantity);
      const end = share(cumulative, data!.totalQuantity);
      startRank = (group.maxRank ?? 100) + 1;
      return {
        ...group,
        label,
        color: palette[i],
        start,
        end,
        percent: share(group.quantity, data!.totalQuantity),
      };
    });
  });
  const activeCohort = $derived(active === undefined ? null : cohorts[active]);
  function cohortMark(index: number): HolderMark {
    const group = cohorts[index];
    return {
      heading: group.label,
      cohort: index,
      lines: [
        count(group.holders) + ' holders · ' + percent(group.percent) + ' of indexed balance',
        assetUnits(group.quantity, decimals) + ' ' + unit,
      ],
    };
  }
  const topHundred = $derived(cohorts[4]?.end ?? 0);
  const whale = $derived(data?.tiers?.[0]);

  function tierRange(index: number) {
    const tiers = data?.tiers;
    if (!tiers) return '';
    const lower = tiers[index].minExclusive;
    const upper = tiers[index - 1]?.minExclusive;
    if (!upper) return 'Over ' + count(lower) + ' ' + unit;
    if (!lower) return 'Up to ' + count(upper) + ' ' + unit;
    return 'Over ' + count(lower) + ' and up to ' + count(upper) + ' ' + unit;
  }
</script>

<section class="explorer-card overview" aria-label="Holders Overview">
  <h2>Holders Overview</h2>
  {#if !data}
    <p class="description">
      Holder analytics are unavailable until token balances have been indexed.
    </p>
  {:else if data.totalQuantity === '0'}
    <p class="description">
      No positive indexed balances for this {asset.standard === 'ERC-20' ? 'token' : 'collection'}.
    </p>
  {:else}
    <p class="description">
      Distribution across {count(asset.holderCount)} indexed {asset.holderCount === 1
        ? 'holder'
        : 'holders'}.
      {#if !data.completeHistory}Transfer history is incomplete.{/if}
    </p>
    <div class="metrics">
      <section class="metric">
        <h3>Top 100 Concentration</h3>
        <strong>{percent(topHundred)}</strong>
        <p>
          Top 5 <b>{percent(cohorts[0]?.end ?? 0)}</b><span class="separator">|</span>Top 10
          <b>{percent(cohorts[1]?.end ?? 0)}</b>
        </p>
      </section>
      <section class="metric">
        <h3>
          Whale Concentration
          <HelpTooltip
            name="Whale Concentration"
            help={'Share of indexed balances held by wallets with more than 100,000 ' +
              (decimals === null ? 'tokens' : unit) +
              '.'}
          />
        </h3>
        <strong>{whale ? percent(share(whale.quantity, data.totalQuantity)) : '—'}</strong>
        <p>
          {#if whale}<b>{count(whale.holders)}</b> whale {whale.holders === 1
              ? 'wallet'
              : 'wallets'} ({percent(share(whale.holders, asset.holderCount))} of holders){:else}Token
            decimals unavailable{/if}
        </p>
      </section>
      <section class="metric">
        <h3>
          Gini Distribution Score <HelpTooltip
            name="Gini Distribution Score"
            help="Measures inequality among indexed holder balances. Zero means equal balances. Higher values mean a greater share is held by fewer wallets."
          />
        </h3>
        <strong>{data.gini === null ? '—' : data.gini.toFixed(4)}</strong>
        <p>
          <b>{count(data.onePercentHolders)}</b>
          {data.onePercentHolders === 1 ? 'holder owns' : 'holders own'} at least 1% of indexed balances
        </p>
      </section>
    </div>
    <div class="panels">
      {#each panels as panel}
        {@const unavailable =
          panel !== 'Holder Concentration' &&
          (panel === 'Tier Distribution' ? !data.tiers : !data.depth)}
        <section class="chart-panel" aria-label={panel}>
          <header class="panel-heading">
            <h3>{panel}</h3>
            {#if !unavailable}
              <div class="switch" role="group" aria-label={panel + ' view'}>
                <button
                  type="button"
                  title="Table view"
                  aria-label="Table view"
                  aria-pressed={!charts[panel]}
                  onclick={() => (charts[panel] = false)}
                >
                  <List size={14} />
                </button>
                <button
                  type="button"
                  title="Chart view"
                  aria-label="Chart view"
                  aria-pressed={charts[panel]}
                  onclick={() => (charts[panel] = true)}
                >
                  {#if panel === 'Holder Concentration'}<ChartPie
                      size={14}
                    />{:else}<ChartNoAxesColumn size={14} />{/if}
                </button>
              </div>
            {/if}
          </header>
          {#if unavailable}
            <p class="no-data">Token decimals are needed to group balances by token amount.</p>
          {:else if panel === 'Holder Concentration' && charts[panel]}
            <div class="concentration">
              <div class="ring">
                <svg
                  viewBox="0 0 100 100"
                  role="group"
                  aria-label="Balance distribution by holder rank"
                >
                  {#each cohorts as cohort, i}
                    {#if cohort.end > cohort.start}
                      <path
                        d={arc(cohort.start, cohort.end)}
                        fill="none"
                        stroke={cohort.color}
                        stroke-width="12"
                        opacity={active === undefined || active === i ? 1 : 0.46}
                        role="button"
                        tabindex="0"
                        aria-label={cohortMark(i).heading + ', ' + cohortMark(i).lines.join(', ')}
                        use:inspection.mark={cohortMark(i)}
                      />
                    {/if}
                  {/each}
                </svg>
                <div class="ring-center">
                  <strong>
                    {activeCohort
                      ? percent(activeCohort.percent)
                      : compactQuantity(data.totalQuantity)}
                  </strong>
                  <span>{activeCohort ? activeCohort.label : unit}</span>
                </div>
              </div>
              <div class="legend" role="group" aria-label="Holder cohorts">
                {#each cohorts as cohort, i}
                  <button
                    type="button"
                    aria-pressed={Boolean(inspection.pinned) && active === i}
                    class:active={active === i}
                    aria-label={cohort.label + ', ' + percent(cohort.percent)}
                    use:inspection.mark={cohortMark(i)}
                  >
                    <i style:background={cohort.color}></i>{cohort.label}
                  </button>
                {/each}
              </div>
            </div>
          {:else if charts[panel]}
            {@const tierView = panel === 'Tier Distribution'}
            {@const rows = tierView ? data.tiers! : data.depth!}
            <div class="bars" class:depth={!tierView}>
              <div class="axis-label">
                {tierView ? 'Share of holders' : 'Wallets above threshold (' + unit + ')'}
              </div>
              {#each rows as row, i}
                {@const portion = share(row.holders, asset.holderCount)}
                {@const mark = {
                  heading: tierView
                    ? tierNames[i] + ' · ' + tierRange(i)
                    : 'Over ' + count(row.minExclusive) + ' ' + unit,
                  lines: [
                    count(row.holders) + ' holders · ' + percent(portion) + ' of wallets',
                    ...(tierView
                      ? [assetUnits(data.tiers![i].quantity, decimals) + ' ' + unit]
                      : []),
                  ],
                }}
                <button
                  type="button"
                  class="bar-row"
                  class:active={inspection.active?.value.heading === mark.heading}
                  aria-label={mark.heading + ', ' + mark.lines.join(', ')}
                  use:inspection.mark={mark}
                >
                  <span>{tierView ? tierNames[i] : '> ' + compact.format(row.minExclusive)}</span>
                  <span class="track"><i style:width={portion + '%'}></i></span>
                  <span>{tierView ? percent(portion) : count(row.holders)}</span>
                </button>
              {/each}
            </div>
          {:else}
            <div class="table-scroll">
              <table aria-label={panel}>
                <thead>
                  {#if panel === 'Holder Concentration'}<tr>
                      <th scope="col">Cohort</th><th scope="col">Quantity</th><th scope="col">
                        % Balance
                      </th>
                    </tr>
                  {:else if panel === 'Tier Distribution'}<tr>
                      <th scope="col">Tier</th><th scope="col">Holders</th><th scope="col">
                        % Holders
                      </th><th scope="col">% Balance</th>
                    </tr>
                  {:else}<tr>
                      <th scope="col">Threshold ({unit})</th><th scope="col">Holders</th><th
                        scope="col"
                      >
                        % Holders
                      </th>
                    </tr>{/if}
                </thead>
                <tbody>
                  {#if panel === 'Holder Concentration'}
                    {#each cohorts as cohort}
                      <tr>
                        <td>{cohort.label}</td><td
                          title={assetUnits(cohort.quantity, decimals) + ' ' + unit}
                        >
                          {compactQuantity(cohort.quantity)}
                        </td><td>{percent(cohort.percent)}</td>
                      </tr>
                    {/each}
                  {:else if panel === 'Tier Distribution'}
                    {#each data.tiers! as tier, i}
                      <tr>
                        <td title={tierRange(i)}>
                          <span aria-hidden="true">{tierIcons[i]}</span>
                          {tierNames[i]}
                        </td><td>{count(tier.holders)}</td><td>
                          {percent(share(tier.holders, asset.holderCount))}
                        </td><td>{percent(share(tier.quantity, data.totalQuantity))}</td>
                      </tr>
                    {/each}
                  {:else}
                    {#each data.depth! as level}
                      <tr>
                        <td>&gt; {count(level.minExclusive)}</td><td>{count(level.holders)}</td><td>
                          {percent(share(level.holders, asset.holderCount))}
                        </td>
                      </tr>
                    {/each}
                  {/if}
                </tbody>
              </table>
            </div>
          {/if}
        </section>
      {/each}
    </div>
  {/if}
</section>
{#if inspection.active}
  <ChartTooltip
    at={inspection.active}
    heading={inspection.active.value.heading}
    lines={inspection.active.value.lines}
    ondismiss={inspection.clear}
  />
{/if}

<style>
  .overview {
    padding: 1.1rem 1.2rem;
    margin-bottom: 0.85rem;
  }
  h2 {
    font-size: 1rem;
    font-weight: 600;
  }
  .description,
  .no-data {
    color: var(--muted);
    font-size: 0.8rem;
  }
  .description {
    margin: 0.1rem 0 0;
  }
  .metrics,
  .panels {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 0.8rem;
    margin-top: 0.85rem;
  }
  .metric,
  .chart-panel {
    min-width: 0;
    border: 1px solid var(--line);
    border-radius: 0.55rem;
  }
  .metric {
    padding: 0.9rem 1rem;
  }
  .metric h3 {
    display: flex;
    align-items: center;
    gap: 0.3rem;
    font-size: 0.69rem;
    font-weight: 530;
    color: var(--muted);
    letter-spacing: 0.035em;
    text-transform: uppercase;
  }
  .metric strong {
    font-size: 1.3rem;
    font-weight: 550;
    font-variant-numeric: tabular-nums;
  }
  .metric p {
    border-top: 1px solid var(--line);
    padding-top: 0.65rem;
    margin-top: 0.6rem;
    font-size: 0.78rem;
  }
  b {
    font-weight: 580;
  }
  .separator {
    color: var(--line);
    margin: 0 0.5rem;
  }
  .panel-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    border-bottom: 1px solid var(--line);
    padding: 0.72rem 0.9rem;
  }
  .panel-heading h3 {
    font-size: 0.87rem;
    font-weight: 530;
  }
  .switch {
    display: flex;
    align-items: center;
    padding: 2px;
    gap: 2px;
    border-radius: 0.36rem;
    background: var(--tint);
    border: 1px solid var(--line);
  }
  .switch button,
  .legend button {
    background: transparent;
    color: var(--muted);
    border: 0;
  }
  .switch button {
    display: grid;
    place-items: center;
    border-radius: 0.25rem;
    width: 1.65rem;
    height: 1.35rem;
  }
  .switch button[aria-pressed='true'] {
    background: var(--panel);
    color: var(--ink);
    box-shadow: 0 1px 3px #10182021;
  }
  .no-data {
    padding: 1rem;
  }
  .concentration {
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 1rem;
    padding: 1rem;
  }
  .ring {
    width: min(10.4rem, 100%);
    aspect-ratio: 1;
    border-radius: 50%;
    display: grid;
    place-items: center;
  }
  .ring svg,
  .ring-center {
    grid-area: 1 / 1;
  }
  .ring svg {
    width: 100%;
    height: 100%;
  }
  .ring path {
    cursor: pointer;
  }
  .ring-center {
    pointer-events: none;
    width: 76%;
    height: 76%;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-direction: column;
    background: var(--panel);
    text-align: center;
    line-height: 1.3;
  }
  .ring-center strong {
    font-size: 1.08rem;
    max-width: 85%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ring-center span {
    color: var(--muted);
    font-size: 0.75rem;
    max-width: 80%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: 0.1rem 0.3rem;
  }
  .legend button {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    padding: 0.12rem 0.2rem;
    font-size: 0.72rem;
    border-radius: 0.25rem;
  }
  .legend .active,
  .legend button[aria-pressed='true'] {
    color: var(--ink);
    background: var(--tint);
  }
  .legend i {
    height: 0.52rem;
    width: 0.52rem;
    border-radius: 50%;
    flex: none;
  }
  .bars {
    padding: 0.85rem 0.9rem;
    display: grid;
    gap: 0.46rem;
    font-size: 0.75rem;
  }
  .axis-label {
    color: var(--muted);
    font-size: 0.72rem;
    margin-bottom: 0.1rem;
    overflow-wrap: anywhere;
  }
  .bar-row.active {
    background: var(--accent-tint);
  }
  .bar-row {
    padding: 0;
    border: none;
    border-radius: 3px;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    display: grid;
    align-items: center;
    grid-template-columns: 4.1rem 1fr auto;
    gap: 0.5rem;
  }
  .bar-row span:last-child {
    text-align: right;
    font-variant-numeric: tabular-nums;
    min-width: 3.55rem;
  }
  .track {
    height: 0.53rem;
    background: var(--tint);
    border-radius: 2px;
  }
  .track i {
    display: block;
    height: 100%;
    border-radius: 2px;
    background: #386df1;
  }
  .depth .track i {
    background: #1abc9c;
  }
  .table-scroll {
    max-width: 100%;
    overflow: auto;
  }
  .table-scroll table {
    font-size: 0.77rem;
  }
  .table-scroll :is(th, td) {
    padding: 0.46rem 0.35rem;
    text-align: right;
  }
  .table-scroll th {
    font-size: 0.71rem;
    font-weight: 560;
  }
  .table-scroll :is(td, th):first-child {
    text-align: left;
    padding-left: 0.85rem;
  }
  .table-scroll :is(td, th):last-child {
    padding-right: 0.85rem;
  }
  @media (max-width: 1090px) {
    .panels {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  @media (max-width: 760px) {
    .metrics,
    .panels {
      grid-template-columns: 1fr;
    }
    .overview {
      padding: 1rem 0.8rem;
    }
    .metric {
      padding: 0.75rem 0.85rem;
    }
  }
</style>
