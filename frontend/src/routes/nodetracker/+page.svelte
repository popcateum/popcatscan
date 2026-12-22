<script lang="ts">
  import type { PageData } from './$types';
  import { Network, Server, Users, Activity } from '@lucide/svelte';
  import Frame from '#lib/more/ToolFrame.svelte';
  import TimePlot from '#lib/explore/TimePlot.svelte';
  import { ChartInspection } from '#lib/charts/inspection.svelte.ts';
  import ChartTooltip from '#lib/charts/ChartTooltip.svelte';
  import { utc } from '#lib/explore/data.ts';
  import '#lib/explore/explore.css';
  let { data }: { data: PageData } = $props();
  const node = $derived(data.result.node),
    client = $derived(node?.client?.split('/') ?? []);
  const rows = $derived(data.result.history.map((r) => ({ time: r.time, values: [r.peers] })));
  let tab = $state('Client');
  const inspect = new ChartInspection<string>();
  const reported = $derived(
    tab === 'Client'
      ? client.slice(0, 2).join('/')
      : tab === 'Client Type'
        ? client[0]
        : (client[2] ?? 'Unknown'),
  );
</script>

<Frame title={data.chainName + ' Node Tracker'} sidebar={false}>
  <div class="explore">
    <section class="x-panel">
      <header class="x-head">
        <h2>Network Overview</h2>
        <span class="x-muted">
          {node ? 'Observed ' + utc(node.time) : 'No recent node observation'}
        </span>
      </header>
      <div class="stats">
        {#each [{ label: 'Monitored RPC nodes', value: node ? '1' : '—', icon: Server }, { label: 'Connected peers', value: node?.peers ?? '—', icon: Users }, { label: 'Network', value: data.chainName, icon: Network }, { label: 'Indexed block at observation', value: node?.height.toLocaleString('en-US') ?? '—', icon: Activity }] as s}<div>
            <s.icon size={19} /><span>{s.label}</span><strong>{s.value}</strong>
          </div>{/each}
      </div>
    </section>
    <section class="x-panel">
      <header class="x-head">
        <h2>Connected Peers</h2>
        <div class="x-tabs">
          {#each [1, 7, 30] as days}<a
              href={'?days=' + days}
              class:active={data.result.days === days}
            >
              {days === 1 ? 'Last 24 Hours' : days + ' Days'}
            </a>{/each}
        </div>
      </header>
      <div class="x-body">
        <TimePlot
          {rows}
          series={[{ name: 'Average peers', color: 'var(--chart-color, #0784c3)' }]}
          unit="peers"
          step={data.result.days === 1 ? 3600 : 86400}
        />
      </div>
    </section>
    <div class="x-grid">
      <section class="x-panel">
        <header class="x-head">
          <h2>Node Stats</h2>
          <div class="x-tabs">
            {#each ['Client', 'Client Type', 'OS'] as t}<button
                aria-pressed={t === tab}
                class:active={t === tab}
                onclick={() => (tab = t)}
              >
                {t}
              </button>{/each}
          </div>
        </header>
        <div class="x-body">
          {#if client.length}<div class="client">
              <button
                type="button"
                class="ring"
                use:inspect.mark={reported}
                aria-label={reported + ' · 1 monitored node, 100%'}
              >
                <strong>1</strong><small>Node</small>
              </button>
              <div>
                <strong>
                  {tab === 'Client'
                    ? client.slice(0, 2).join('/')
                    : tab === 'Client Type'
                      ? client[0]
                      : (client[2] ?? 'Unknown')}
                </strong><small class="x-help">1 monitored RPC node</small>
              </div>
            </div>{:else}<p class="x-state">No client information provided by the RPC.</p>{/if}
        </div>
      </section>
      <section class="x-panel">
        <header class="x-head"><h2>Top Countries</h2></header>
        <div class="x-state">
          The Popcateum RPC reports its peer count. Geographic locations are unavailable.
        </div>
      </section>
    </div>
  </div>
</Frame>
{#if inspect.active}<ChartTooltip
    at={inspect.active}
    heading={inspect.active.value}
    lines={['1 monitored node · 100%']}
    ondismiss={inspect.clear}
  />{/if}

<style>
  .stats {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(145px, 1fr));
    gap: 20px;
    padding: 22px;
  }
  .stats div {
    display: grid;
    gap: 5px;
  }
  .stats :global(svg) {
    color: var(--blue);
  }
  .stats span,
  .ring small {
    color: var(--muted);
    font-size: 0.77rem;
  }
  .stats strong {
    font-size: 1.3rem;
    font-weight: 550;
  }
  .client {
    display: flex;
    align-items: center;
    gap: 20px;
    overflow-wrap: anywhere;
    font-size: 0.85rem;
  }
  .ring {
    background: var(--panel);
    color: var(--ink);
    cursor: default;
    width: 82px;
    height: 82px;
    flex: none;
    border-radius: 100%;
    border: 10px solid var(--primary);
    display: grid;
    align-content: center;
    text-align: center;
    gap: 2px;
  }
  .ring strong {
    font-size: 1.3rem;
  }
</style>
