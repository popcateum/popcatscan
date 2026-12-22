<script lang="ts">
  import ReportTools from '#lib/reports/ReportTools.svelte';
  import { ArrowUpRight, Coins, FileCode2, Globe, Layers3, Pencil } from '@lucide/svelte';
  import { afterNavigate, goto } from '$app/navigation';
  import type { PageData } from './$types';
  import { assetAmount, assetUnits, nameOf } from '#lib/assets/format.ts';
  import { count, short } from '#lib/format.ts';
  import Frame from '#lib/detail/Frame.svelte';
  import CopyButton from '#lib/detail/CopyButton.svelte';
  import Pager from '#lib/detail/Pager.svelte';
  import Empty from '#lib/detail/Empty.svelte';
  import RecordNav from '#lib/detail/RecordNav.svelte';
  import Activity from '#lib/assets/Activity.svelte';
  import HoldersOverview from '#lib/assets/HoldersOverview.svelte';
  import ContractWorkspace from '#lib/detail/ContractWorkspace.svelte';
  import { contractFragmentRedirect } from '#lib/detail/contract-views.ts';
  import '#lib/assets/assets.css';

  let { data }: { data: PageData } = $props();
  const asset = $derived(data.asset);
  const nft = $derived(asset.standard !== 'ERC-20');
  const holderPath = $derived(data.path + '?tab=holders');
  const transferPath = $derived(data.path + '?tab=transfers');
  const contractPath = $derived(data.path + '?tab=contract#code');
  const supply = $derived(asset.totalSupply == null ? null : BigInt(asset.totalSupply));
  const indexedQuantity = $derived(BigInt(asset.holdersOverview?.totalQuantity ?? '0'));
  const denominator = $derived(supply && supply > 0n ? supply : indexedQuantity);
  const officialSite = $derived.by(() => {
    if (!data.profile?.website) return null;
    try {
      const site = new URL(data.profile.website);
      return site.protocol === 'https:' && !site.username && !site.password ? site : null;
    } catch {
      return null;
    }
  });
  const hashTabs: Record<string, typeof data.tab> = {
    '#balances': 'holders',
    '#transfers': 'transfers',
  };

  function followHash() {
    const url = new URL(window.location.href);
    const contractLink = contractFragmentRedirect(url);
    if (contractLink) {
      void goto(contractLink, { replace: true, reset: false });
      return;
    }
    const section = hashTabs[url.hash];
    if (section && section !== data.tab) {
      url.searchParams.set('tab', section);
      url.searchParams.delete('page');
      void goto(url, { replace: true, reset: false });
    }
  }
  afterNavigate(followHash);
</script>

<svelte:window onhashchange={followHash} />
<svelte:head><title>{nameOf(asset)} | PopcatScan</title></svelte:head>
<Frame
  title={nft ? 'NFT Collection' : 'Token'}
  subtitle={nameOf(asset) +
    (asset.symbol && asset.symbol !== nameOf(asset) ? ' (' + asset.symbol + ')' : '')}
  trail={nft ? 'NFT Collection' : 'Token Tracker'}
  logoSrc={data.profile?.logoUrl ? data.path + '/logo' : undefined}
>
  {#snippet logoFallback()}
    <span class="asset-icon title-icon" aria-hidden="true">
      {#if nft}<Layers3 size={16} />{:else}<Coins size={16} />{/if}
    </span>
  {/snippet}
  <ReportTools
    kind={nft ? 'collection' : 'token'}
    address={asset.address}
    notices={data.notices}
    live={data.overview?.dataMode === 'live'}
  >
    {#snippet controls()}
      <div class="token-toolbar">
        <span class="standard">
          {#if nft}<Layers3 size={13} />{:else}<Coins size={13} />{/if}{asset.standard}
        </span>
        {#if officialSite}
          <a
            class="project-website"
            href={officialSite.href}
            title={officialSite.href}
            aria-label={'Official website, ' + officialSite.hostname + ' (opens in a new tab)'}
            target="_blank"
            rel="noopener noreferrer"
          >
            <Globe size={14} aria-hidden="true" />
            <span>{officialSite.hostname}</span>
            <ArrowUpRight size={13} aria-hidden="true" />
          </a>
        {/if}
      </div>
    {/snippet}
    {#snippet actions()}
      <a href={data.path + '/update'}><Pencil size={15} /> Update project information</a>
    {/snippet}
  </ReportTools>
  <div class="summary-cards">
    <section class="explorer-card">
      <h2>Overview</h2>
      <dl>
        <div>
          <dt>Total Supply</dt>
          <dd>
            {supply === null
              ? 'Unavailable'
              : nft
                ? assetUnits(asset.totalSupply!, 0)
                : assetAmount(asset.totalSupply!, asset.decimals, asset.symbol)}
          </dd>
        </div>
        <div>
          <dt>Holders</dt>
          <dd>
            {#if asset.indexed}<a href={holderPath}>
                {count(asset.holderCount)}
              </a>{:else}Unavailable{/if}
          </dd>
        </div>
        <div>
          <dt>Transfers</dt>
          <dd><a href={transferPath}>{count(asset.transferCount)}</a></dd>
        </div>
      </dl>
    </section>
    <section class="explorer-card">
      <h2>Activity</h2>
      <dl>
        <div>
          <dt>Latest Transfer Block</dt>
          <dd>
            {#if asset.lastTransferBlock !== null}<a href={'/block/' + asset.lastTransferBlock}>
                #{count(asset.lastTransferBlock)}
              </a>{:else}—{/if}
          </dd>
        </div>
        {#if asset.rank !== null}<div>
            <dt>{nft ? 'Collection' : 'Token'} Rank by Transfers</dt>
            <dd>#{count(asset.rank)}</dd>
          </div>{/if}
        {#if nft}<div>
            <dt>Mint Events</dt>
            <dd>
              <a href={'/nft-latest-mints?contract=' + asset.address}>{count(asset.mintCount)}</a>
            </dd>
          </div>{/if}
      </dl>
    </section>
    <section class="explorer-card">
      <h2>Project information</h2>
      <dl>
        <div>
          <dt>
            {nft ? 'Collection' : 'Token'} Contract{#if !nft && asset.decimals != null}
              (with {asset.decimals} decimals){/if}
          </dt>
          <dd>
            <FileCode2 size={14} />
            <a class="explorer-code" href={'/address/' + asset.address} title={asset.address}>
              {asset.address}
            </a>
            <CopyButton value={asset.address} label="contract address" />
          </dd>
        </div>
        {#if data.profile?.description}<div><dt>Description</dt><dd>{data.profile.description}</dd></div>{/if}
      </dl>
    </section>
  </div>
  {#if !asset.indexed}<p class="source">
      Metadata from the live contract. Indexed transfers and holders will appear here as transfer
      events are collected.
    </p>{/if}
  <RecordNav
    label="Token sections"
    items={[
      { text: 'Transfers', href: transferPath, active: data.tab === 'transfers' },
      { text: 'Holders', href: holderPath, active: data.tab === 'holders' },
      {
        text: 'Contract',
        href: contractPath,
        active: data.tab === 'contract',
        verified: asset.verifiedContract,
      },
      ...(nft
        ? [
            { text: 'Mints', href: '/nft-latest-mints?contract=' + asset.address },
            { text: 'Trades', href: '/nft-trades?contract=' + asset.address },
          ]
        : [{ text: 'Token Flow', href: '/tokenflow?contract=' + asset.address }]),
    ]}
  />
  {#if data.tab === 'holders'}
    {@const result = data.holders}
    <div id="balances" class="tab-panel">
      {#key asset.address}<HoldersOverview {asset} />{/key}
    </div>
    <section class="explorer-card" aria-label="Token holders">
      <div class="explorer-toolbar">
        <span>
          <strong>{count(result.total)}</strong> indexed {result.total === 1 ? 'holder' : 'holders'}
        </span><Pager
          page={result.page}
          pageSize={result.pageSize}
          total={result.total}
          path={holderPath}
        />
      </div>
      {#if result.items.length}
        <div class="explorer-table-scroll">
          <table>
            <thead>
              <tr>
                <th>Rank</th><th>Address</th><th class="explorer-right">
                  Quantity
                </th>{#if denominator > 0n}<th class="explorer-right">
                    {supply && supply > 0n ? 'Percentage of supply' : 'Share of indexed balance'}
                  </th>{/if}
              </tr>
            </thead>
            <tbody>
              {#each result.items as holder, i (holder.address)}<tr>
                  <td>{count((result.page - 1) * result.pageSize + i + 1)}</td>
                  <td>
                    <a
                      class="explorer-code"
                      title={holder.address}
                      href={'/address/' + holder.address}
                    >
                      {short(holder.address, 9)}
                    </a>
                    <CopyButton value={holder.address} label="holder address" />
                  </td>
                  <td class="explorer-right">
                    {nft
                      ? assetUnits(holder.quantity, 0)
                      : assetAmount(holder.quantity, asset.decimals, asset.symbol)}
                  </td>
                  {#if denominator > 0n}<td class="explorer-right">
                      {assetUnits(
                        ((BigInt(holder.quantity) * 1000000n) / denominator).toString(),
                        4,
                      )}%
                    </td>{/if}
                </tr>{/each}
            </tbody>
          </table>
        </div>
      {:else}<Empty
          title={result.page > 1 ? 'No holders on this page' : 'No indexed holders'}
        />{/if}
      <div class="footer">
        Positive balances from indexed transfer events.<Pager
          page={result.page}
          pageSize={result.pageSize}
          total={result.total}
          path={holderPath}
        />
      </div>
    </section>
  {:else if data.tab === 'contract'}
    <ContractWorkspace address={asset.address} path={data.path} data={data.workspace} />
  {:else}
    <div id="transfers" class="tab-panel">
      <Activity
        kind={data.activity.kind}
        path={data.activity.path}
        filters={data.activity.filters}
        transfers={data.activity.transfers}
        now={data.now}
        single
      />
    </div>
  {/if}
</Frame>

<style>
  .title-icon {
    vertical-align: middle;
    margin-inline-end: 0.35rem;
    color: var(--blue);
  }
  .token-toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    min-width: 0;
  }
  .standard {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    background: var(--tint);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 1rem);
    padding: 0.16rem 0.55rem;
    flex: none;
    font-size: 0.75rem;
    font-weight: 580;
  }
  .project-website {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    min-width: 0;
    min-height: 30px;
    padding: 0.24rem 0.55rem;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 7px);
    color: var(--ink);
    background: var(--panel);
    font-size: 0.8rem;
  }
  .project-website:hover {
    background: var(--tint);
    text-decoration: none;
  }
  .project-website span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .project-website :global(svg) {
    flex: none;
    color: var(--blue);
  }
  .tab-panel {
    scroll-margin-top: 6.5rem;
  }
  .summary-cards {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 0.85rem;
    margin: 0 0 1.3rem;
  }
  .summary-cards section {
    min-width: 0;
    padding: 1rem;
  }
  h2 {
    margin: 0 0 1rem;
    font-size: 0.96rem;
    font-weight: 620;
  }
  dl,
  dd {
    margin: 0;
  }
  dl {
    display: grid;
    gap: 0.8rem;
  }
  dt {
    text-transform: uppercase;
    letter-spacing: 0.035em;
    color: var(--muted);
    font-size: 0.69rem;
    margin: 0 0 0.18rem;
  }
  dd {
    font-size: 0.87rem;
    overflow-wrap: anywhere;
  }
  dd :global(svg) {
    vertical-align: -2px;
  }
  .source,
  .footer {
    font-size: 0.8rem;
    color: var(--muted);
  }
  .source {
    margin: 0 0 1rem;
  }
  .footer {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    border-top: 1px solid var(--line);
    padding: 0.9rem 1.2rem;
  }
  @media (max-width: 760px) {
    .summary-cards {
      grid-template-columns: 1fr;
    }
  }
  :global(:where([data-design='popcateum'])) {
    h2 {
      font: 0.86rem/1.5 var(--pixel);
      border-bottom: 1px dashed var(--line);
      padding-bottom: 0.6rem;
    }
  }
</style>
