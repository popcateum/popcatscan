<script lang="ts">
  import type { Filters, Stream, Trade, Transfer } from './types';
  import type { PageResult } from '#lib/types.ts';
  import ListDownload from '#lib/detail/ListDownload.svelte';
  import ListFilters from '#lib/detail/ListFilters.svelte';
  import ListFooter from '#lib/detail/ListFooter.svelte';
  import Pager from '#lib/detail/Pager.svelte';
  import Coverage from './Coverage.svelte';
  import Empty from '#lib/detail/Empty.svelte';
  import { datetime } from '#lib/detail/format.ts';
  import { age, count, short } from '#lib/format.ts';
  import { currencySymbol } from '#lib/network.ts';
  const nativeSymbol = $derived(currencySymbol());
  import { assetAmount, assetUnits, tokenUrl, zeroAddress } from './format';
  import TokenCell from './TokenCell.svelte';
  import Wallet from './Wallet.svelte';
  import WindowFilter from './WindowFilter.svelte';
  import './assets.css';

  let {
    kind,
    path,
    filters,
    transfers = null,
    trades = null,
    now,
    single = false,
    wallet = false,
  }: {
    kind: Stream;
    path: string;
    filters: Filters;
    transfers?: PageResult<Transfer> | null;
    trades?: PageResult<Trade> | null;
    now: number;
    single?: boolean;
    wallet?: boolean;
  } = $props();
  let absolute = $state(false);
  const page = $derived(trades ?? transfers!);
  const base = $derived(path.split('?')[0]);
  const active = $derived(
    !!(
      filters.address ||
      filters.tx ||
      filters.days ||
      filters.tokenId ||
      (!single && filters.contract)
    ),
  );
  const isNft = $derived(kind !== 'tokens');
  const descriptions = {
    tokens: 'ERC-20 transfer events in indexed blocks.',
    nfts: 'ERC-721 and ERC-1155 transfer events in indexed blocks.',
    mints: 'NFT transfers from the null address, including ERC-1155 batch mint items.',
    trades: 'NFT sales identified from supported Seaport order fulfillment events.',
  };
</script>

<section class="explorer-card" id="activity">
  {#snippet filtersForm()}
    <form class="asset-filters" action={base} method="GET">
      {#if single}<input type="hidden" name="tab" value="transfers" />{/if}
      {#if !single && page.pageSize !== 25}<input
          type="hidden"
          name="pageSize"
          value={page.pageSize}
        />{/if}
      {#if !single}<label class="asset-wide">
          Contract
          <input
            name="contract"
            placeholder="0x… contract address"
            value={filters.contract}
            pattern={'0[xX][0-9a-fA-F]{40}'}
            title="Enter a 0x-prefixed address with 40 hex characters"
            spellcheck="false"
          />
        </label>{/if}
      <label class="asset-wide">
        {kind === 'trades' ? 'Buyer or seller' : 'From or to'}
        <input
          name="address"
          placeholder="0x… wallet address"
          value={filters.address}
          pattern={'0[xX][0-9a-fA-F]{40}'}
          title="Enter a 0x-prefixed address with 40 hex characters"
          spellcheck="false"
        />
      </label>
      {#if isNft}<label class="asset-id-filter">
          Token ID<input
            name="tokenId"
            placeholder="Token ID"
            inputmode="numeric"
            pattern="[0-9]+"
            maxlength="78"
            value={filters.tokenId}
          />
        </label>{/if}
      {#if filters.tx}<label>
          Transaction hash<input
            name="tx"
            value={filters.tx}
            pattern={'0[xX][0-9a-fA-F]{64}'}
            spellcheck="false"
          />
        </label>{/if}
      <WindowFilter value={filters.days} /><button type="submit">Apply</button>{#if active}<a
          href={single ? base + '?tab=transfers' : base}
        >
          Clear
        </a>{/if}
    </form>
  {/snippet}
  {#if single}<h2 class="explorer-card-heading">Transfers</h2>
    {@render filtersForm()}{/if}
  <div class="explorer-toolbar">
    <div>
      {!single && !wallet ? 'A total of ' : ''}<strong>{count(page.total)}</strong>
      {kind === 'trades'
        ? page.total === 1
          ? 'trade'
          : 'trades'
        : kind === 'mints'
          ? page.total === 1
            ? 'mint'
            : 'mints'
          : page.total === 1
            ? 'transfer'
            : 'transfers'}
      {#if !single && !wallet}<small class="list-subtitle">{descriptions[kind]}</small>{/if}
    </div>
    <div class="list-actions">
      {#if !single && !wallet}
        <ListFilters {active}>{@render filtersForm()}</ListFilters>
        <ListDownload items={page.items} filename={base.slice(1) + '-' + page.page} />
      {/if}
      <Pager page={page.page} pageSize={page.pageSize} total={page.total} {path} />
    </div>
  </div>
  {#if page.items.length}
    <div class="explorer-table-scroll">
      <table class="asset-events">
        <thead>
          <tr>
            <th scope="col">Transaction Hash</th>{#if kind !== 'trades'}<th scope="col">
                Action
              </th>{/if}<th scope="col">Block</th>
            <th scope="col">
              <button
                class="explorer-text-button"
                onclick={() => (absolute = !absolute)}
                title="Switch between age and UTC timestamp"
              >
                {absolute ? 'Date Time (UTC)' : 'Age'}
              </button>
            </th>
            {#if kind === 'trades'}<th scope="col">Marketplace</th>{/if}
            <th scope="col">{kind === 'trades' ? 'Seller' : 'From'}</th><th
              scope="col"
              aria-label="Transfer direction"
            ></th>
            <th scope="col">{kind === 'trades' ? 'Buyer' : 'To'}</th>
            <th scope="col" class="explorer-right">{isNft ? 'Quantity' : 'Amount'}</th>
            {#if !single}<th scope="col">{isNft ? 'Collection' : 'Token'}</th>{/if}
            {#if isNft}<th scope="col">Token ID</th>{/if}
            {#if kind === 'trades'}<th scope="col" class="explorer-right">Payment</th>{/if}
          </tr>
        </thead><tbody>
          {#each transfers?.items ?? [] as event (event.hash + ':' + event.logIndex + ':' + event.batchIndex)}
            {@const formatted = isNft
              ? assetUnits(event.amount, 0)
              : assetAmount(event.amount, event.decimals, event.symbol)}
            <tr>
              <td>
                <a class="explorer-code" href={'/tx/' + event.hash} title={event.hash}>
                  {short(event.hash, 5)}
                </a>
              </td>
              <td>
                <span class="explorer-method">
                  {event.from === zeroAddress
                    ? 'Mint'
                    : event.to === zeroAddress
                      ? 'Burn'
                      : 'Transfer'}
                </span>
              </td>
              <td><a href={'/block/' + event.blockNumber}>{event.blockNumber}</a></td>
              <td title={datetime(event.timestamp)}>
                {absolute ? datetime(event.timestamp) : age(event.timestamp, now)}
              </td>
              <td><Wallet address={event.from} /></td><td class="explorer-flow-cell">
                <span class="explorer-transfer-icon" aria-hidden="true">→</span>
              </td><td><Wallet address={event.to} /></td>
              <td class="explorer-right">
                <span class="asset-clamp" title={formatted}>{formatted}</span>
              </td>
              {#if !single}<td><TokenCell item={event} address={event.contractAddress} /></td>{/if}
              {#if isNft}<td>
                  {#if event.tokenId != null}<a
                      class="asset-clamp"
                      href={tokenUrl(event.contractAddress, event.tokenId)}
                      title={event.tokenId}
                    >
                      {event.tokenId}
                    </a>{:else}—{/if}
                </td>{/if}
            </tr>
          {/each}
          {#each trades?.items ?? [] as trade}
            {@const native = trade.paymentToken === null || trade.paymentToken === zeroAddress}
            {@const payment = assetAmount(
              trade.paymentAmount,
              native ? 18 : trade.paymentDecimals,
              native ? nativeSymbol : trade.paymentSymbol,
            )}
            <tr>
              <td>
                <a class="explorer-code" href={'/tx/' + trade.hash} title={trade.hash}>
                  {short(trade.hash, 5)}
                </a>
              </td>
              <td><a href={'/block/' + trade.blockNumber}>{trade.blockNumber}</a></td>
              <td title={datetime(trade.timestamp)}>
                {absolute ? datetime(trade.timestamp) : age(trade.timestamp, now)}
              </td>
              <td>{trade.marketplace}</td>
              <td><Wallet address={trade.seller} /></td><td class="explorer-flow-cell">
                <span class="explorer-transfer-icon" aria-hidden="true">→</span>
              </td><td><Wallet address={trade.buyer} /></td>
              <td class="explorer-right">{assetUnits(trade.amount, 0)}</td>
              <td>
                <TokenCell item={trade} address={trade.contractAddress} />
              </td>
              <td>
                <a
                  class="asset-clamp"
                  href={tokenUrl(trade.contractAddress, trade.tokenId)}
                  title={trade.tokenId}
                >
                  {trade.tokenId}
                </a>
              </td>
              <td class="explorer-right">
                <span
                  class="asset-clamp"
                  title={trade.paymentToken && !native
                    ? payment + ' · ' + trade.paymentToken
                    : payment}
                >
                  {payment}
                </span>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    {#if single || wallet}<div class="explorer-table-footer">
        <Pager page={page.page} pageSize={page.pageSize} total={page.total} {path} />
      </div>{/if}
  {:else}
    <Empty
      title={wallet && !page.total
        ? 'No indexed ' + filters.standard + ' transfers for this address'
        : active || page.page > 1
          ? 'No matching events on this page'
          : kind === 'trades'
            ? 'No indexed NFT trades'
            : kind === 'mints'
              ? 'No indexed NFT mints'
              : 'No indexed transfers'}
      body={wallet
        ? ''
        : active || page.page > 1
          ? 'Change the filters or return to the first page.'
          : kind === 'trades'
            ? 'Sales appear when supported marketplace orders are indexed.'
            : 'Events appear as matching blocks are indexed.'}
    />
  {/if}
  {#if !single && !wallet}<ListFooter
      {path}
      page={page.page}
      pageSize={page.pageSize}
      total={page.total}
    /><Coverage />{/if}
</section>
