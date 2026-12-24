<script lang="ts">
  const routes = [
    ['/tools/balance', 'Native or token balance at a canonical block or UTC timestamp.'],
    ['/tools/export', 'Download CSV records for a selected dataset and range.'],
    ['/tools/broadcast', 'Broadcast a signed transaction on the configured network.', 'POST'],
    ['/contract-tools/search', 'Search verified source code, contract names, compiler versions and indexed direct deployments.'],
    ['/contract-tools/similar', 'Compare deployed bytecode against verified contracts by address and similarity level.'],
    ['/contract-tools/vyper', 'Compile single-file Vyper source and return ABI and bytecode.', 'POST'],
    ['/estimate-transfer', 'Estimate a native transfer with from, to and a positive wei amount. No transaction is signed or sent.'],
    ['/more/gas', 'Current fee quotes, sampled quote history, hourly heatmap and gas spenders.'],
    ['/more/dex', 'Indexed swaps and pools recognized by their V2 or V3 events.'],
    ['/more/nodes', 'Peer counts and client observations from the configured RPC node.'],
    ['/more/labels', 'Browse chain-derived address labels.'],
    ['/more/names', 'Look up names and addresses on the configured network.'],
    ['/services/approvals', 'Find indexed approval events and check current grants for an owner.'],
    ['/services/messages', 'Browse transactions containing plain UTF-8 messages.'],
    ['/services/advanced-filter', 'Filter transactions and indexed transfers by address, amount and block range.'],
    ['/services/signatures', 'List published signatures. POST verifies and publishes a signed message.'],
    ['/blockchain/pending', 'Pending and queued transactions visible to this node.'],
    ['/blockchain/internal', 'Nested EVM calls. Use block=<height> to trace a specific block.'],
    [
      '/blockchain/accounts',
      'Positive native balances ranked at one state root. The response describes coverage.',
    ],
    ['/blockchain/verified', 'Published Solidity source matches. Search with q.'],
    ['/verification/compilers', 'Solidity releases available for web verification.'],
    ['/verification', 'Submit address, compiler, contract (source.sol:Name) and inline Solidity Standard JSON input. Returns a job ID.', 'POST'],
    ['/verification/{id}', 'Verification result, failure detail or queue status.'],
    ['/contract/{address}/implementation', 'ERC-1967 implementation address and its runtime verification status at the indexed block.'],
    ['/contract/{address}/interface', 'Verified function ABI, runtime code hash, chain identity and block for this deployment. Add proxy=true to resolve an ERC-1967 implementation.'],
    ['/contract/{address}/read', 'Call an ABI-declared read function. Supply encoded data, abiAddress, codeHash and optional proxy or from. Returns encoded result and block identity.', 'POST'],
    [
      '/blockchain/verified/{address}',
      'Source files, compiler settings, ABI, runtime hash and verification block. Use summary=true for verification metadata only.',
    ],
    [
      '/blockchain/{kind}',
      'Indexed lists for cross-chain, deposits, builder-requests, withdrawals, blobs, aa, authorizations, forks and uncles. Use q for an exact identifier or block number.',
    ],
    [
      '/tokens',
      'ERC-20 contracts ranked by indexed transfer activity. Filter by name, symbol or address with q.',
    ],
    [
      '/token/{address}/holders',
      'Positive indexed token balances, ordered by quantity. Supports page and pageSize.',
    ],
    ['/native-transfers', 'EIP-7708 protocol logs. Filter with address or tx and paginate with page and pageSize. Amounts are wei strings.'],
    ['/token-transfers', 'Transfer events. Filter by standard, contract, address, tx or tokenId.'],
    ['/token/{address}/profile', 'Approved project description, website and logo URL.'],
    ['/token/{address}/logo', 'Approved project logo as a static WebP image.'],
    ['/token/{address}/profile/challenge', 'Request the signing message for a profile update. For a logo, send logoWebpBase64 containing a square static WebP up to 512 px and 128 KiB.', 'POST'],
    ['/token/{address}/profile/submissions', 'Submit the same profile fields with the challenge nonce and wallet signature.', 'POST'],
    ['/token/{address}/profile/submissions/{id}', 'Look up a project review receipt.'],
    [
      '/token/{address}',
      'Token or collection metadata, indexed transfer counts and observed holders.',
    ],
    [
      '/token/{address}/flow',
      'Directed ERC-20 transfer totals per address pair. Accepts days and limit.',
    ],
    ['/nfts', 'Collections ranked by indexed NFT transfer activity.'],
    ['/nft/{address}/{id}', 'Indexed NFT item, attributes and metadata refresh status.'],
    ['/nft/{address}/{id}/metadata', 'Refresh this item from its token URI.', 'POST'],
    ['/nft/{address}/{id}/image', 'Cached artwork thumbnail for this item.'],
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
    ['/block/{height-or-hash}', 'Block details by height or hash. gasUsed measures capacity and chargedGas sums receipts. Amsterdam includes slotNumber and blockAccessListHash.'],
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
      match: (path: string) => /^\/(block|tx|transactions|overview|contract\/|verification)/.test(path),
    },
    { id: 'address-api', name: 'Addresses', match: (path: string) => path.startsWith('/address') },
    {
      id: 'asset-api',
      name: 'Tokens & NFTs',
      match: (path: string) => /^\/(token|nft)/.test(path),
    },
    {
      id: 'resource-api',
      name: 'Statistics & Search',
      match: (path: string) => /^\/(resources|search)/.test(path),
    },
    { id: 'more-api', name: 'More tools', match: (path: string) => /^\/(tools|contract-tools|more|services)\//.test(path) },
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
        {#each routes.filter(([path]) => group.match(path)) as [path, description, method] (path)}
          <div class="endpoint">
            <div><span>{method ?? 'GET'}</span> <code>{path}</code></div>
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
    border-radius: var(--control-radius, 5px);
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
    border-radius: var(--control-radius, 4px);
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
