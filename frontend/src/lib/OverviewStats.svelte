<script lang="ts">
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

<section class="stats panel" aria-label="Network overview">
  <div class="prices group">
    <div class="metric">
      <div class="icon">
        {#if data.branding?.chainLogo}<img src={data.branding.chainLogo} width="27" height="27" alt="" />{:else if o?.chainId === 1}<Ether size={27} />{:else}<Network size={23} />{/if}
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
            {#if q}<small class="muted">@ {q.btc.toFixed(6)} BTC</small>{/if}
          </div>{:else}<span class="cap">Network</span>
          <div class="value">{data.chainName}</div>{/if}
      </div>
    </div>
    <div class="metric">
      <div class="icon"><Globe size={24} strokeWidth={1.45} /></div>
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
      <div class="icon"><Server size={23} strokeWidth={1.55} /></div>
      <div>
        <span class="cap">Transactions</span><a class="value" href="/txs">
          {o ? count(o.totalTransactions) : '—'}
        </a>
      </div>
      <div class="right">
        <span class="cap">Gas price</span><span class="value">
          {gasPrice(o?.gasPriceGwei)} <small>Gwei</small>
        </span>
      </div>
    </div>
    <div class="metric">
      <div class="icon"><Box size={24} strokeWidth={1.45} /></div>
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
    <a class="cap" href="/chart/tx?days=14">Transaction history in 14 days</a><HistoryChart
      history={o?.history ?? []}
    />
  </div>
</section>

<style>
  .stats {
    padding: 20px 0;
    display: grid;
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
  .group {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }
  .metric {
    display: flex;
    align-items: center;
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
    flex: none;
    color: var(--ink);
    text-align: center;
  }
  .cap {
    display: block;
    font-size: 0.75rem;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    font-weight: 400;
    line-height: 1.5;
    color: var(--muted);
    margin-bottom: 3px;
  }
  .value {
    line-height: 1.4;
    color: var(--ink);
    font-weight: 400;
    font-size: 0.9375rem;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .value small {
    font-size: 0.81rem;
    font-weight: 430;
  }
  .right {
    margin-left: auto;
    text-align: right;
  }
  .history .cap {
    margin-bottom: 7px;
  }
  .history {
    display: flex;
    flex-direction: column;
    justify-content: center;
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
</style>
