<script lang="ts">
  const routes = [
    ['/blockchain/pending', 'Pending and queued transactions visible to this node.'],
    ['/blockchain/internal', 'Nested EVM calls. Use block=<height> to trace a specific block.'],
    [
      '/blockchain/accounts',
      'Positive native balances ranked at one state root. The response describes coverage.',
    ],
    ['/blockchain/verified', 'Published Solidity source matches. Search with q.'],
    [
      '/blockchain/verified/{address}',
      'Source files, compiler settings, runtime hash and verification block.',
    ],
    [
      '/blockchain/{kind}',
      'Indexed lists for cross-chain, deposits, withdrawals, blobs, aa, authorizations, forks and uncles. Use q for an exact identifier or block number.',
    ],
    [
      '/tokens',
      'ERC-20 contracts ranked by indexed transfer activity. Filter by name, symbol or address with q.',
    ],
    [
      '/token/{address}/holders',
      'Positive indexed token balances, ordered by quantity. Supports page and pageSize.',
    ],
    ['/token-transfers', 'Transfer events. Filter by standard, contract, address, tx or tokenId.'],
    [
      '/token/{address}',
      'Token or collection metadata, indexed transfer counts and observed holders.',
    ],
    [
      '/token/{address}/flow',
      'Directed ERC-20 transfer totals per address pair. Accepts days and limit.',
    ],
    ['/nfts', 'Collections ranked by indexed NFT transfer activity.'],
    ['/nfts/top-mints', 'Collections ranked by mint entries.'],
    ['/nfts/transfers', 'ERC-721 and ERC-1155 transfer entries.'],
    ['/nfts/mints', 'NFT mint entries from the zero address.'],
    [
      '/nfts/trades',
      'Recognized marketplace orders with matched NFT movements and payment details.',
    ],
    [
      '/resources/stats',
      'Activity, daily UTC series and top addresses for a period. Use days (1–90) and an optional inclusive Unix end timestamp.',
    ],
    [
      '/resources/network-summary',
      'Indexed network activity over the previous 24 hours, including block utilization and transaction fees.',
    ],
    ['/overview', 'Network, latest activity and daily transaction counts.'],
    ['/blocks', 'Paginated blocks, newest first.'],
    ['/transactions', 'Paginated transactions, newest first.'],
    ['/block/{height-or-hash}', 'Block details by height or full hash.'],
    ['/block/{height-or-hash}/transactions', 'Transactions included in a block.'],
    ['/tx/{hash}', 'Transaction details and execution status.'],
    ['/address/{address}', 'Indexed transaction count for an address.'],
    [
      '/address/{address}/profile',
      'Native balance and nonce at the indexed block, first and latest sends, first direct funding transfer, and token holdings derived from indexed transfer events.',
    ],
    [
      '/address/{address}/transactions',
      'Direct transactions involving an address. Filter with direction=all, in, out or self.',
    ],
    [
      '/address/{address}/internal',
      'Indexed internal calls involving the address. The response reports historical trace coverage.',
    ],
    ['/address/{address}/blocks', 'Canonical blocks produced by this address, newest first.'],
    [
      '/address/{address}/analytics',
      'Direct transaction counts, successful transfer values, paid execution fees and activity by UTC day.',
    ],
    ['/search?q={query}', 'Resolve a block, transaction or address to an explorer path.'],
  ];
  const groups = [
    {
      id: 'chain-api',
      name: 'Blockchain',
      match: (path: string) => /^\/(block|tx|transactions|overview)/.test(path),
    },
    { id: 'address-api', name: 'Addresses', match: (path: string) => path.startsWith('/address') },
    {
      id: 'asset-api',
      name: 'Tokens & NFTs',
      match: (path: string) => /^\/(token|nfts)/.test(path),
    },
    {
      id: 'resource-api',
      name: 'Statistics & Search',
      match: (path: string) => /^\/(resources|search)/.test(path),
    },
  ];
</script>

<svelte:head><title>Explorer API | PopcatScan</title></svelte:head>
<div class="container docs">
  <aside aria-label="API documentation">
    <a href="#api-overview">Overview</a>{#each groups as group}<a href={'#' + group.id}>
        {group.name}
      </a>{/each}<a href="#units">Pagination &amp; units</a>
  </aside>
  <article>
    <h1 id="api-overview">Explorer API</h1>
    <p class="intro">
      Read indexed blockchain data from the Rust API. Resource paths start with <code>/api</code>.
      The default local API port is <code>8080</code>.
    </p>
    {#each groups as group}
      <section class="panel" id={group.id}>
        <header><h2>{group.name}</h2></header>
        {#each routes.filter(([path]) => group.match(path)) as [path, description] (path)}
          <div class="endpoint">
            <div><span>GET</span> <code>{path}</code></div>
            <p>{description}</p>
          </div>
        {/each}
      </section>
    {/each}
    <section class="panel guide" id="units">
      <h2>Pagination &amp; units</h2>
      <p>
        List endpoints accept <code>page</code> (starting at 1) and <code>pageSize</code> (1–100,
        default 25). Responses include <code>items</code>, <code>total</code>, <code>page</code> and
        <code>pageSize</code>. Native currency values are decimal strings in wei. Token amounts and
        NFT identifiers are decimal strings in contract base units. Block timestamps are Unix
        seconds. Blockchain lists also return <code>status</code> and <code>note</code> to describe node
        availability and coverage. Validator deposit and withdrawal amounts use gwei.
      </p>
    </section>
  </article>
</div>

<style>
  .docs {
    padding-block: 26px 54px;
    display: grid;
    grid-template-columns: 195px minmax(0, 1fr);
    align-items: start;
    gap: 32px;
  }
  aside {
    position: sticky;
    top: 74px;
    display: grid;
    gap: 2px;
    padding: 6px 10px 6px 0;
    border-right: 1px solid var(--line);
  }
  aside a {
    padding: 6px 10px;
    font-size: 0.87rem;
    color: var(--muted);
    border-radius: 5px;
  }
  aside a:hover {
    color: var(--blue);
    background: var(--tint);
    text-decoration: none;
  }
  article section,
  h1 {
    scroll-margin-top: 72px;
  }
  .intro {
    color: var(--muted);
    margin: 0 0 18px;
  }
  @media (max-width: 750px) {
    .docs {
      grid-template-columns: 1fr;
      gap: 12px;
    }
    aside {
      position: static;
      display: flex;
      flex-wrap: wrap;
      border-right: 0;
      padding: 0;
      gap: 4px;
    }
    aside a {
      border: 1px solid var(--line);
      font-size: 0.77rem;
    }
  }
  h1 {
    font-size: 1.52rem;
    letter-spacing: -0.04em;
    margin-bottom: 18px;
  }
  h2 {
    font-size: 1.04rem;
  }
  header,
  .guide {
    padding: 20px;
  }
  .panel {
    margin-bottom: 17px;
    overflow: hidden;
  }
  .panel p {
    font-size: 0.86rem;
    color: var(--muted);
    line-height: 1.7;
  }
  .guide p {
    margin-top: 5px;
  }
  .endpoint {
    border-top: 1px solid var(--line);
    display: grid;
    grid-template-columns: 1fr 1.1fr;
    gap: 15px;
    align-items: center;
    padding: 13px 20px;
  }
  .endpoint span {
    color: var(--green);
    background: var(--tint);
    font-size: 0.68rem;
    font-weight: 650;
    padding: 3px 6px;
    border-radius: 4px;
    margin-right: 6px;
  }
  .endpoint code {
    font-size: 0.84rem;
    overflow-wrap: anywhere;
  }
  code {
    color: var(--ink);
  }
  @media (max-width: 660px) {
    .endpoint {
      grid-template-columns: 1fr;
      gap: 4px;
    }
  }
</style>
