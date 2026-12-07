<script lang="ts">
  import { ArrowRight, Box, FileText, Layers3 } from '@lucide/svelte';
  import { age, amount, short } from './format';
  import { createdTokenLabel } from './detail/format';
  import { currencySymbol } from './network';
  const symbol = $derived(currencySymbol());
  import type { Overview } from './types';
  import CustomizeFeed from './CustomizeFeed.svelte';
  import { feedNames, type FeedKind } from './dashboard';
  import type { Transfer } from './assets/types';
  import { assetAmount, nameOf, tokenUrl } from './assets/format';
  let {
    kind,
    overview,
    now,
    events,
    position,
  }: {
    kind: FeedKind;
    overview: Overview | null;
    now: number;
    events: Transfer[] | null;
    position: number;
  } = $props();
  const blocks = $derived(kind === 'blocks');
  const title = $derived(feedNames[kind]);
  const paths = {
    blocks: '/blocks',
    txs: '/txs',
    transfers: '/tokentxns',
    mints: '/nft-latest-mints',
  };
  const links = {
    blocks: 'blocks',
    txs: 'transactions',
    transfers: 'token transfers',
    mints: 'NFT mints',
  };
  let utc = $state(false);
  function time(timestamp: number) {
    return utc
      ? new Date(timestamp * 1000).toISOString().slice(11, 19) + ' UTC'
      : age(timestamp, now);
  }
</script>

<section class="feed panel">
  <header>
    <h2>{title}</h2>
    <CustomizeFeed {kind} {position} />
  </header>
  {#snippet when(ts: number)}
    <button
      class="time"
      title={utc ? 'Show relative age' : 'Show UTC time'}
      aria-label={'Change time display: ' + time(ts)}
      onclick={() => (utc = !utc)}
    >
      {time(ts)}
    </button>
  {/snippet}
  <div class="rows">
    {#snippet tile()}
      <span class="tile">
        {#if blocks}<Box size={22} strokeWidth={1.5} />{:else}<FileText
            size={21}
            strokeWidth={1.5}
          />{/if}
      </span>
    {/snippet}
    {#if blocks}
      {#each overview?.latestBlocks ?? [] as b, i (b.hash)}
        <div class="row">
          <div class="first">
            {@render tile()}
            <div class="identity">
              <a class="id" href={'/block/' + b.number}>{b.number}</a>{@render when(b.timestamp)}
            </div>
          </div>
          <div class="detail">
            <div>
              Fee Recipient <a href={'/address/' + b.miner} title={b.miner}>{short(b.miner, 4)}</a>
            </div>
            <div>
              <a href={'/block/' + b.number + '#transactions'}>
                {b.transactionCount} txns
              </a>{#if overview?.latestBlocks[i + 1] && b.timestamp - overview.latestBlocks[i + 1].timestamp < 600}<small>
                  {' '}in {b.timestamp - overview.latestBlocks[i + 1].timestamp} secs
                </small>{/if}
            </div>
          </div>
          <span class="tag" title="Block gas utilization">
            {b.gasLimit ? ((100 * b.gasUsed) / b.gasLimit).toFixed(1) + '% gas' : '—'}
          </span>
        </div>
      {:else}<div class="empty">
          {overview
            ? 'Waiting for the first indexed block.'
            : 'Block data is temporarily unavailable.'}
        </div>{/each}
    {:else if kind === 'txs'}
      {#each overview?.latestTransactions ?? [] as tx (tx.hash)}
        <div class="row">
          <div class="first">
            {@render tile()}
            <div class="identity">
              <a class="id txid" href={'/tx/' + tx.hash} title={tx.hash}>
                {short(tx.hash, 4)}
              </a>{@render when(tx.timestamp)}
            </div>
          </div>
          <div class="detail">
            <div>From <a href={'/address/' + tx.from} title={tx.from}>{short(tx.from, 5)}</a></div>
            <div>
              To {#if tx.to}<a href={'/address/' + tx.to} title={tx.to}>
                  {short(tx.to, 5)}
                </a>{:else if tx.contractAddress}<a href={'/address/' + tx.contractAddress}
                  title={'Contract creation: ' + tx.contractAddress}>
                  {createdTokenLabel(tx) ?? short(tx.contractAddress, 5)} (Created)
                </a>{:else}<span class="muted">Contract creation</span>{/if}
            </div>
          </div>
          <span class="tag" title={tx.value + ' wei'}>{amount(tx.value)} {symbol}</span>
        </div>
      {:else}<div class="empty">
          {overview
            ? 'Waiting for the first indexed transaction.'
            : 'Transaction data is temporarily unavailable.'}
        </div>{/each}
    {:else}
      {#each events ?? [] as item (item.hash + '/' + item.logIndex + '/' + item.batchIndex)}
        <div class="row">
          <div class="first">
            <span class="tile"><Layers3 size={22} /></span>
            <div class="identity">
              <a class="id" href={'/tx/' + item.hash} title={item.hash}>
                {short(item.hash, 5)}
              </a>{@render when(item.timestamp)}
            </div>
          </div>
          <div class="detail">
            <div><a href={tokenUrl(item.contractAddress, item.tokenId)}>{nameOf(item)}</a></div>
            <div>To <a href={'/address/' + item.to}>{short(item.to, 5)}</a></div>
          </div>
          <span class="tag" title={assetAmount(item.amount, item.decimals, item.symbol)}>
            {item.tokenId === null
              ? assetAmount(item.amount, item.decimals, item.symbol)
              : '#' + item.tokenId}
          </span>
        </div>
      {:else}<div class="empty">
          {events === null ? 'Feed temporarily unavailable.' : 'No matching indexed events.'}
        </div>{/each}
    {/if}
  </div>
  <a class="all" href={paths[kind]}>
    View all {links[kind]}
    <ArrowRight size={14} />
  </a>
</section>

<style>
  .feed {
    overflow: hidden;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .feed header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    border-bottom: 1px solid var(--line);
    padding: 14px 16px;
    min-height: 60px;
  }
  h2 {
    font-weight: 500;
    font-size: 0.9375rem;
  }
  .rows {
    padding: 2px 16px;
    overflow-y: auto;
    max-height: 30.3rem;
    flex: 1;
  }
  .row {
    display: grid;
    grid-template-columns: minmax(0, 0.93fr) minmax(0, 1.23fr) auto;
    align-items: center;
    gap: 9px;
    min-height: 77px;
    line-height: 1.5;
  }
  .row + .row {
    border-top: 1px solid var(--line);
  }
  .first {
    display: flex;
    align-items: center;
    gap: 11px;
    min-width: 0;
  }
  .tile {
    display: grid;
    place-items: center;
    width: 48px;
    height: 48px;
    flex: none;
    border-radius: 8px;
    background: var(--tint);
    color: var(--muted);
  }
  .identity {
    min-width: 0;
  }
  .id {
    font-size: 0.90625rem;
    font-weight: 400;
  }
  .txid {
    white-space: nowrap;
  }
  .identity .time {
    display: block;
    color: var(--muted);
    font-size: 0.748rem;
    white-space: nowrap;
    padding: 0;
    border: none;
    background: transparent;
    text-align: left;
  }
  .detail {
    font-size: 0.90625rem;
    min-width: 0;
  }
  .detail > div {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .detail small {
    color: var(--muted);
    font-size: 0.765rem;
  }
  .tag {
    color: var(--ink);
    border: 1px solid var(--line);
    background: var(--panel);
    border-radius: 6px;
    font-size: 0.7rem;
    max-width: 115px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: 3px 7px;
    font-weight: 520;
  }
  .all {
    margin-top: auto;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    border-top: 1px solid var(--line);
    background: var(--tint);
    color: var(--muted);
    height: 50px;
    font-size: 0.75rem;
    font-weight: 500;
    letter-spacing: 0.035em;
    text-transform: uppercase;
    text-decoration: none;
  }
  .all:hover {
    background: var(--accent-tint);
    color: var(--blue);
  }
  .empty {
    padding: 32px 0;
    color: var(--muted);
    font-size: 0.86rem;
  }
  @media (max-width: 1230px) and (min-width: 971px) {
    .rows {
      padding-inline: 13px;
    }
    .row {
      gap: 6px;
    }
    .tile {
      width: 33px;
      height: 37px;
    }
    .first {
      gap: 7px;
    }
    .id,
    .detail {
      font-size: 0.79rem;
    }
    .tag {
      font-size: 0.64rem;
      padding: 3px 5px;
    }
  }
  @media (max-width: 970px) {
    .row {
      grid-template-columns: 1fr 1.24fr auto;
    }
  }
  @media (max-width: 550px) {
    .feed header {
      padding: 12px 14px;
      min-height: 49px;
    }
    .rows {
      padding-inline: 13px;
    }
    .tile {
      display: none;
    }
    .row {
      min-height: 62px;
      grid-template-columns: minmax(0, 0.82fr) minmax(0, 1.27fr) auto;
      gap: 4px;
    }
    .id,
    .detail {
      font-size: 0.75rem;
    }
    .detail small,
    .identity .time {
      font-size: 0.67rem;
    }
    .tag {
      font-size: 0.61rem;
      padding: 3px 4px;
    }
    .first {
      gap: 0;
    }
  }
</style>
