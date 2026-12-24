<script lang="ts">
  import { afterNavigate, goto } from '$app/navigation';
  import { ChevronDown, ListFilter } from '@lucide/svelte';
  import type { WalletTab } from './types';
  import { contractFragmentRedirect } from '#lib/detail/contract-views.ts';

  let { address, tab, verified, isContract, protocol }: {
    address: string;
    tab: WalletTab;
    verified: boolean;
    isContract: boolean;
    protocol: boolean;
  } = $props();
  const path = $derived('/address/' + address);
  const sections: [WalletTab, string][] = [
    ['transactions', 'Transactions'],
    ['internal', 'Internal Transactions'],
    ['erc20', 'Token Transfers (ERC-20)'],
    ['erc721', 'NFT Transfers (ERC-721)'],
    ['erc1155', 'NFT Transfers (ERC-1155)'],
    ['mined', 'Blocks Produced'],
    ['analytics', 'Analytics'],
    ['assets', 'Assets'],
  ];
  const otherPages = [
    ['/txCrossChain', 'Cross-Chain Transactions'],
    ['/txsAA', 'AA Transactions'],
    ['/txnAuthList', 'EIP-7702 Authorizations'],
    ['/txsBeaconDeposit', 'Beacon Deposits'],
    ['/txsBuilderRequests', 'Builder Requests'],
    ['/txsBeaconWithdrawal', 'Beacon Withdrawals'],
  ];
  const hashTabs: Record<string, WalletTab> = {
    transactions: 'transactions',
    internaltx: 'internal',
    tokentxns: 'erc20',
    tokentxnsErc721: 'erc721',
    tokentxnsErc1155: 'erc1155',
    mine: 'mined',
    analytics: 'analytics',
    assets: 'assets',
    'asset-multichain': 'assets',
    'asset-tokens': 'assets',
    'asset-nfts': 'assets',
  };
  let more: HTMLDetailsElement;
  let trigger: HTMLElement;

  function followHash() {
    const url = new URL(window.location.href);
    const contractLink = isContract && contractFragmentRedirect(url);
    if (contractLink) {
      void goto(contractLink, { replace: true, reset: false });
      return;
    }
    const section = hashTabs[url.hash.slice(1)];
    if (section && !url.searchParams.has('tab')) {
      url.hash = '';
      url.searchParams.set('tab', section);
      void goto(url, { replace: true, reset: false });
    }
  }
  afterNavigate(() => {
    if (more) more.open = false;
    followHash();
  });
  function outside(event: PointerEvent) {
    if (more.open && event.target instanceof Node && !more.contains(event.target))
      more.open = false;
  }
  function escape(event: KeyboardEvent) {
    if (more.open && event.key === 'Escape') {
      more.open = false;
      trigger.focus();
    }
  }
</script>

<svelte:window onpointerdown={outside} onkeydown={escape} onhashchange={followHash} />
<div class="bar">
  <nav aria-label="Address activity" data-sveltekit-reset="false">
    {#if protocol}
      <a href={path} aria-current={tab === 'native' ? 'page' : undefined}>EIP-7708 Logs</a>
    {/if}
    {#each sections as [key, label]}
      <a
        href={key === 'transactions' && !protocol ? path : path + '?tab=' + key}
        aria-current={tab === key ? 'page' : undefined}
      >
        {label}
      </a>
    {/each}
    {#if isContract}<a
        href={path + '?tab=contract'}
        aria-current={tab === 'contract' ? 'page' : undefined}
      >
        Contract {#if verified}<span class="check" aria-label="Verified">✓</span>{/if}
      </a>{/if}
  </nav>
  <details bind:this={more}>
    <summary bind:this={trigger}>
      <ListFilter size={14} /> Other Transactions <ChevronDown size={13} />
    </summary>
    <div class="menu">
      {#each otherPages as [url, label]}
        <a href={url + '?q=' + address}>{label}</a>
      {/each}
    </div>
  </details>
</div>

<style>
  .check {
    color: var(--green);
  }
  a[aria-current='page'] .check {
    color: inherit;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 12px;
    justify-content: space-between;
    margin: 22px 0 12px;
  }
  nav {
    display: flex;
    align-items: center;
    gap: 5px;
    flex-wrap: wrap;
    min-width: 0;
    font-size: 0.79rem;
    font-weight: 550;
  }
  nav a {
    display: inline-block;
    white-space: nowrap;
    padding: 6px 9px;
    border-radius: var(--control-radius, 6px);
    color: var(--muted);
    background: var(--tint);
  }
  nav a:hover {
    background: var(--accent-tint);
    color: var(--blue);
    text-decoration: none;
  }
  nav a[aria-current='page'] {
    color: white;
    background: #0877bd;
  }
  details {
    flex: none;
    position: relative;
    font-size: 0.8rem;
  }
  summary {
    display: flex;
    align-items: center;
    gap: 6px;
    list-style: none;
    color: var(--ink);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 6px);
    cursor: pointer;
    padding: 6px 9px;
  }
  summary:hover {
    background: var(--tint);
  }
  summary::-webkit-details-marker {
    display: none;
  }
  .menu {
    position: absolute;
    top: calc(100% + 5px);
    right: 0;
    z-index: 3;
    width: max-content;
    background: var(--panel);
    padding: 5px;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 8px);
    box-shadow: var(--popup-shadow, 0 5px 15px #10172215);
  }
  .menu a {
    display: block;
    padding: 6px 8px;
    color: var(--ink);
    border-radius: var(--control-radius, 4px);
  }
  .menu a:hover {
    color: var(--blue);
    background: var(--tint);
    text-decoration: none;
  }
  @media (max-width: 1100px) {
    .bar {
      flex-wrap: wrap;
      gap: 8px;
    }
    .menu {
      left: 0;
      right: auto;
    }
  }
  @media (max-width: 650px) {
    .bar {
      margin-top: 16px;
    }
    nav {
      flex-wrap: nowrap;
      overflow-x: auto;
      width: 100%;
      padding: 4px 0 7px;
      scrollbar-width: thin;
      -webkit-overflow-scrolling: touch;
    }
    nav a {
      scroll-margin-inline: 4px;
    }
  }
  :global(:where([data-design='popcateum'])) {
    nav a,
    summary {
      border: 2px solid;
      border-color: var(--edge);
    }
    nav a {
      color: var(--ink);
      background: var(--desktop);
    }
    nav a[aria-current='page'] {
      color: var(--navy);
      background: var(--mint);
      box-shadow: 2px 2px var(--shade);
    }
    summary {
      box-shadow: var(--key-shadow);
    }
  }
</style>
