<script lang="ts">
  import { popcateum } from './design.ts';
  import PixelIcon from './PixelIcon.svelte';
  import { Globe, Server, Network, Box } from '@lucide/svelte';
  import type { LayoutData } from '../routes/$types';
  import { count, gasPrice, usd } from './format';
  import HistoryChart from './HistoryChart.svelte';
  import Ether from './Ether.svelte';
  import { currencySymbol } from './network';
  const symbol = $derived(currencySymbol());
  let { data }: { data: LayoutData } = $props();
  const o = $derived(data.overview);
  const q = $derived(data.market);
</script>

<section class:window={popcateum} class:panel={!popcateum} aria-label="Network overview">
  {#if popcateum}
    <header class="titlebar">
      <PixelIcon name="server" />
      <h2>Network Overview</h2>
      <span class="ridges"></span>
    </header>
  {/if}
  <div class="stats">
    <div class="prices group">
      <div class="metric">
        <div class="icon">
          {#if data.branding?.chainLogo}
            <img src={data.branding.chainLogo} width="27" height="27" alt="" />
          {:else if o?.chainId === 1}
            <Ether size={27} />
          {:else if popcateum}
            <PixelIcon name="network" size={24} />
          {:else}
            <Network size={23} />
          {/if}
        </div>
        <div>
          {#if o?.chainId === 1}<span class="cap">Ether price</span>
            <div
              title={q
                ? 'CoinGecko · ' + new Date(q.last_updated_at * 1000).toUTCString()
                : 'Market quote unavailable'}
              class="value"
            >
              {q ? usd(q.usd) : '—'}
              {#if popcateum && q?.usd_24h_change != null}
                <small class:negative={q.usd_24h_change < 0} class="change">
                  ({q.usd_24h_change >= 0 ? '+' : ''}{q.usd_24h_change.toFixed(2)}%)
                </small>
              {/if}
              {#if q}<small class="muted">@ {q.btc.toFixed(6)} BTC</small>{/if}
            </div>{:else}<span class="cap">Network</span>
            <div class="value">{data.chainName}</div>{/if}
        </div>
      </div>
      <div class="metric">
        <div class="icon">
          {#if popcateum}<PixelIcon name="coin" size={24} />{:else}<Globe size={24} strokeWidth={1.45} />{/if}
        </div>
        <div>
          {#if o?.chainId === 1}<span class="cap">Market cap</span>
            <div class="value">{q ? usd(q.usd_market_cap) : '—'}</div>{:else}<span class="cap">
              Native currency
            </span>
            <div class="value">{symbol}</div>{/if}
        </div>
      </div>
    </div>
    <div class="group double">
      <div class="metric">
        <div class="icon">
          {#if popcateum}<PixelIcon name="file" size={24} />{:else}<Server size={23} strokeWidth={1.55} />{/if}
        </div>
        <div>
          <span class="cap">Transactions</span><a class="value" href="/txs">
            {o ? count(o.totalTransactions) : '—'}
          </a>
        </div>
        <div class="right">
          <span class="cap">Gas price</span>
          {#snippet gas()}{gasPrice(o?.gasPriceGwei)} <small>Gwei</small>{/snippet}
          {#if popcateum}
            <a class="value" href="/gastracker" title="Gas Tracker">{@render gas()}</a>
          {:else}
            <span class="value">{@render gas()}</span>
          {/if}
        </div>
      </div>
      <div class="metric">
        <div class="icon">
          {#if popcateum}<PixelIcon name="blocks" size={24} />{:else}<Box size={24} strokeWidth={1.45} />{/if}
        </div>
        <div>
          <span class="cap">Latest block</span>{#if o?.latestBlock != null}<a
              class="value"
              href={'/block/' + o.latestBlock}
            >
              {count(o.latestBlock)}
            </a>{:else}<span class="value">—</span>{/if}
        </div>
        <div class="right">
          <span class="cap">Indexed blocks</span><a class="value" href="/blocks">
            {o ? count(o.totalBlocks) : '—'}
          </a>
        </div>
      </div>
    </div>
    <div class="history">
      <a class="cap" href="/chart/tx?days=14">Transaction history {popcateum ? '·' : 'in'} 14 days</a>
      <HistoryChart history={o?.history ?? []} />
    </div>
  </div>
</section>

<style>
  .stats {
    display: grid;
  }
  .group,
  .history {
    display: flex;
    flex-direction: column;
  }
  .group {
    justify-content: space-between;
  }
  .metric {
    display: flex;
    align-items: center;
  }
  .icon {
    flex: none;
  }
  .cap {
    display: block;
    text-transform: uppercase;
    color: var(--muted);
    margin-bottom: 3px;
  }
  .value {
    line-height: 1.4;
    font-variant-numeric: tabular-nums;
  }
  .right {
    margin-left: auto;
    text-align: right;
  }
  .history .cap {
    margin-bottom: 7px;
  }
  .history {
    justify-content: center;
  }

  :global(:where([data-design='classic'])) {
    .stats {
      padding: 20px 0;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      min-height: 158px;
    }
    .group,
    .history {
      padding: 0 18px;
    }
    .stats > div + div {
      border-left: 1px solid var(--line);
    }
    .metric {
      gap: 13px;
      min-height: 43px;
    }
    .metric + .metric {
      border-top: 1px solid var(--line);
      padding-top: 15px;
      margin-top: 13px;
    }
    .icon {
      width: 26px;
      color: var(--ink);
      text-align: center;
    }
    .cap {
      font-size: 0.75rem;
      letter-spacing: 0.5px;
      font-weight: 400;
      line-height: 1.5;
    }
    .value {
      color: var(--ink);
      font-weight: 400;
      font-size: 0.9375rem;
      white-space: nowrap;
    }
    .value small {
      font-size: 0.81rem;
      font-weight: 430;
    }
    @media (max-width: 1200px) {
      .group,
      .history {
        padding-inline: 18px;
      }
      .metric {
        gap: 9px;
      }
      .value {
        font-size: 0.92rem;
      }
      .value small {
        font-size: 0.75rem;
      }
    }
    @media (max-width: 970px) {
      .stats {
        grid-template-columns: 1fr 1.1fr;
      }
      .stats .history {
        grid-column: 1/-1;
        border-left: 0;
        border-top: 1px solid var(--line);
        margin: 17px 20px 0;
        padding: 15px 0 0;
      }
      .history {
        max-height: 140px;
      }
      .stats {
        padding: 18px 0;
      }
    }
    @media (max-width: 600px) {
      .stats {
        grid-template-columns: 1fr;
        padding: 0 18px;
      }
      .group,
      .history {
        padding: 15px 0;
      }
      .stats > div + div {
        border-left: 0;
        border-top: 1px solid var(--line);
      }
      .prices {
        flex-direction: row;
        gap: 12px;
      }
      .prices .metric + .metric {
        border: 0;
        margin: 0;
        padding: 0;
      }
      .prices .icon {
        display: none;
      }
      .prices .metric:last-child {
        text-align: right;
      }
      .prices .value small {
        display: none;
      }
      .double .metric + .metric {
        margin-top: 10px;
        padding-top: 10px;
      }
      .stats .history {
        margin: 0;
        padding: 13px 0 16px;
      }
      .cap {
        font-size: 0.64rem;
      }
      .value {
        font-size: 0.94rem;
      }
    }
  }

  :global(:where([data-design='popcateum'])) {
    .titlebar {
      padding-inline: 0.85rem;
    }
    .ridges {
      max-width: 3rem;
      margin-left: auto;
    }
    .stats {
      padding: 1rem 0;
      grid-template-columns: 0.95fr 1.05fr 1.05fr;
      background: var(--panel);
      border: 2px solid;
      border-color: var(--inset-edge);
      margin-top: 4px;
    }
    .group,
    .history {
      min-width: 0;
      padding: 0 1.25rem;
    }
    .stats > div + div {
      border-left: 1px dashed var(--edge-mid);
    }
    .metric {
      gap: 0.875rem;
      min-height: 3.2rem;
    }
    .metric > div {
      min-width: 0;
    }
    .metric + .metric {
      border-top: 1px dashed var(--line);
      padding-top: 0.85rem;
      margin-top: 0.85rem;
    }
    .icon {
      display: grid;
      place-items: center;
      width: 2.35rem;
      height: 2.35rem;
      color: var(--navy);
      background: var(--mint);
      border: 1px solid var(--navy);
      box-shadow: 2px 2px var(--navy);
    }
    .prices .metric + .metric .icon {
      background: var(--butter);
    }
    .double .metric:first-child .icon {
      background: var(--pink);
    }
    .double .metric + .metric .icon {
      background: #aef1fc;
    }
    .cap {
      font-size: 0.76rem;
      letter-spacing: 0.035em;
    }
    .value {
      font-size: 1.04rem;
      font-weight: bold;
      overflow-wrap: anywhere;
    }
    .value small {
      font-size: 0.8rem;
      font-weight: 400;
    }
    .change {
      color: var(--green);
    }
    .negative {
      color: var(--red);
    }
    @media (max-width: 1180px) {
      .group,
      .history {
        padding-inline: 0.9rem;
      }
      .metric {
        gap: 0.7rem;
      }
      .value {
        font-size: 0.94rem;
      }
    }
    @media (max-width: 970px) {
      .stats {
        grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr);
      }
      .stats .history {
        grid-column: 1/-1;
        border-left: 0;
        border-top: 1px dashed var(--line);
        margin: 1rem 1rem 0;
        padding: 0.85rem 0 0;
      }
    }
    @media (max-width: 680px) {
      .stats {
        grid-template-columns: minmax(0, 1fr);
        padding: 0 0.85rem;
      }
      .group {
        padding: 0.85rem 0;
      }
      .stats > div + div {
        border-left: 0;
        border-top: 1px dashed var(--line);
      }
      .prices {
        flex-direction: row;
        gap: 0.75rem;
      }
      .prices .metric + .metric {
        border: 0;
        margin: 0;
        padding: 0;
      }
      .prices .icon,
      .prices .value .muted {
        display: none;
      }
      .prices .metric:last-child {
        text-align: right;
      }
      .metric {
        min-height: 2.5rem;
      }
      .icon {
        width: 2rem;
        height: 2rem;
      }
      .double .metric + .metric {
        margin-top: 0.65rem;
        padding-top: 0.65rem;
      }
      .stats .history {
        margin: 0;
        padding: 0.85rem 0;
      }
      .cap {
        font-size: 0.68rem;
      }
    }
    @media (max-width: 365px) {
      .icon {
        display: none;
      }
    }
  }
</style>
