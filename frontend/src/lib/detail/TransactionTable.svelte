<script lang="ts">
  import type { Snippet } from 'svelte';
  import PnsName from '../PnsName.svelte';
  import { Eye, FileCode2 } from '@lucide/svelte';
  import type { PageResult, Tx } from '#lib/types.ts';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import { age, createdTokenLabel, datetime, method, num, short, units } from './format';
  import ListFooter from './ListFooter.svelte';
  import ListDownload from './ListDownload.svelte';
  import Empty from './Empty.svelte';
  import Pager from './Pager.svelte';
  let {
    result,
    path,
    now,
    address = '',
    heading = 'Transactions',
    tools,
    listing = false,
  }: {
    result: PageResult<Tx>;
    path: string;
    now: number;
    address?: string;
    heading?: string;
    tools?: Snippet;
    listing?: boolean;
  } = $props();
  const detailed = $derived(listing || !!address);
  let absolute = $state(false);
  let showGasPrice = $state(false);
  let preview = $state('');
</script>

<section class="explorer-card" aria-label={heading || 'Transactions'}>
  {#if heading}<h2 class="explorer-card-heading">{heading}</h2>{/if}
  <div class="explorer-toolbar">
    <span>
      {listing ? 'A total of ' : ''}<strong>{num(result.total)}</strong>
      {result.total === 1 ? 'transaction' : 'transactions'}{listing ? ' found' : ''}
    </span>
    {#if tools}{@render tools()}{:else}<div class="actions">
        {#if listing}<ListDownload
            items={result.items}
            filename={'transactions-' + result.page}
          />{/if}<Pager page={result.page} pageSize={result.pageSize} total={result.total} {path} />
      </div>{/if}
  </div>
  {#if result.items.length}
    <div class="explorer-table-scroll">
      <table>
        <thead>
          <tr>
            {#if detailed}<th scope="col" aria-label="Transaction preview"></th>{/if}
            <th scope="col">Transaction Hash</th><th scope="col">Method</th><th scope="col">
              Block
            </th>
            <th scope="col">
              <button
                class="explorer-text-button"
                onclick={() => (absolute = !absolute)}
                title="Switch between age and UTC timestamp"
              >
                {absolute ? 'Date Time (UTC)' : 'Age'}
              </button>
            </th>
            <th scope="col">From</th><th scope="col" aria-label="Direction"></th><th scope="col">
              To
            </th><th scope="col" class="explorer-right">Amount</th>
            {#if detailed}<th scope="col" class="explorer-right">
                <button
                  class="explorer-text-button"
                  type="button"
                  title="Switch between execution fee and gas price"
                  onclick={() => (showGasPrice = !showGasPrice)}
                >
                  {showGasPrice ? 'Gas Price' : 'Txn Fee'}
                </button>
              </th>{/if}
          </tr>
        </thead>
        <tbody>
          {#each result.items as tx (tx.hash)}
            <tr>
              {#if detailed}
                <td class="preview-cell">
                  <button
                    class="preview-button"
                    aria-label={'Preview transaction ' + tx.hash}
                    title="Preview transaction"
                    aria-expanded={preview === tx.hash}
                    onclick={() => (preview = preview === tx.hash ? '' : tx.hash)}
                  >
                    <Eye size={14} />
                  </button>
                </td>
              {/if}
              <td>
                {#if tx.status === false}<span
                    class="explorer-failed-mark"
                    aria-label="Failed transaction"
                    title="Failed transaction"
                  >
                    !
                  </span>{/if}
                <a class="explorer-code" href={'/tx/' + tx.hash} title={tx.hash}>
                  {short(tx.hash)}
                </a>
              </td>
              <td><span class="explorer-method">{method(tx)}</span></td>
              <td><a href={'/block/' + tx.blockNumber}>{tx.blockNumber}</a></td>
              <td title={datetime(tx.timestamp)}>
                {absolute ? datetime(tx.timestamp) : age(tx.timestamp, now)}
              </td>
              <td>
                {#if tx.from.toLowerCase() === address.toLowerCase()}
                  <span class="explorer-code" title={tx.from}><PnsName address={tx.from} />{short(tx.from, 5)}</span>
                {:else}
                  <a class="explorer-code" href={'/address/' + tx.from} title={tx.from}>
                    <PnsName address={tx.from} />{short(tx.from, 5)}
                  </a>
                {/if}
              </td>
              <td class="explorer-flow-cell">
                {#if address}
                  <span
                    class="explorer-direction"
                    class:out={tx.from.toLowerCase() === address.toLowerCase()}
                  >
                    {tx.from.toLowerCase() === address.toLowerCase()
                      ? tx.to?.toLowerCase() === address.toLowerCase()
                        ? 'SELF'
                        : 'OUT'
                      : 'IN'}
                  </span>
                {:else}<span class="explorer-transfer-icon" aria-hidden="true">→</span>{/if}
              </td>
              <td>
                {#if !tx.to && tx.contractAddress}
                  {@const label = createdTokenLabel(tx)}
                  <a class="created-contract explorer-code" href={'/address/' + tx.contractAddress}
                    title={'Contract creation: ' + tx.contractAddress + (label ? ' · ' + label : '')}>
                    <FileCode2 size={13} aria-hidden="true" />{short(tx.contractAddress, 5)}
                  </a>
                  {#if label}<a class="created-token" href={'/address/' + tx.contractAddress} title={label}>
                    {label}
                  </a>{/if}
                {:else if !tx.to}<span class="explorer-muted">Contract creation</span>
                {:else if tx.to.toLowerCase() === address.toLowerCase()}<span
                    class="explorer-code"
                    title={tx.to}
                  >
                    <PnsName address={tx.to} />{short(tx.to, 5)}
                  </span>
                {:else}<a class="explorer-code" href={'/address/' + tx.to} title={tx.to}>
                    <PnsName address={tx.to} />{short(tx.to, 5)}
                  </a>{/if}
              </td>
              <td class="explorer-right" title={units(tx.value, 18) + ' ' + symbol}>
                {units(tx.value, 18, 8)}
                {symbol}
              </td>
              {#if detailed}
                <td class="explorer-right explorer-muted">
                  {#if showGasPrice}
                    {tx.gasPrice === null ? '—' : units(tx.gasPrice, 9) + ' Gwei'}
                  {:else if tx.gasUsed != null && tx.gasPrice != null}
                    {@const fee = (BigInt(tx.gasUsed) * BigInt(tx.gasPrice)).toString()}
                    <span title={units(fee, 18) + ' ' + symbol}>{units(fee, 18, 8)}</span>
                  {:else}—{/if}
                </td>
              {/if}
            </tr>
            {#if detailed && preview === tx.hash}
              <tr class="preview-row">
                <td colspan="10">
                  <div class="preview">
                    <span>
                      <small>Status</small>{tx.status === null
                        ? 'Unknown'
                        : tx.status
                          ? 'Success'
                          : 'Failed'}
                    </span>
                    <span><small>Timestamp</small>{datetime(tx.timestamp)}</span>
                    <span>
                      <small>Gas used / limit</small>{tx.gasUsed === null ? '—' : num(tx.gasUsed)} / {num(
                        tx.gas,
                      )}
                    </span>
                    <span><small>Position in block</small>{num(tx.transactionIndex)}</span>
                    <a href={'/tx/' + tx.hash}>View transaction details →</a>
                  </div>
                </td>
              </tr>
            {/if}
          {/each}
        </tbody>
      </table>
    </div>
  {:else}
    <Empty
      title="No transactions on this page"
      body={result.total
        ? 'Use the page controls to browse indexed transactions.'
        : 'Transactions will appear here once they have been indexed.'}
    />
  {/if}
  {#if listing}<ListFooter
      {path}
      page={result.page}
      pageSize={result.pageSize}
      total={result.total}
    />
  {:else if result.items.length || (tools && result.page > 1)}
    <div class="explorer-table-footer">
      <Pager page={result.page} pageSize={result.pageSize} total={result.total} {path} />
    </div>
  {/if}
</section>

<style>
  .created-token {
    display: block;
    max-width: 16rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 0.75rem;
  }
  .created-contract {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 0.55rem;
    flex-wrap: wrap;
  }
  td.preview-cell {
    width: 1px;
    padding-right: 0;
  }
  .preview-button {
    display: grid;
    place-items: center;
    color: var(--muted);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 5px);
    width: 1.6rem;
    height: 1.6rem;
  }
  .preview-button:hover,
  .preview-button[aria-expanded='true'] {
    background: var(--tint);
    color: var(--blue);
  }
  .preview-row td {
    background: var(--tint);
  }
  .preview {
    display: flex;
    gap: 1rem 2.5rem;
    align-items: center;
    flex-wrap: wrap;
    white-space: normal;
  }
  .preview small {
    display: block;
    color: var(--muted);
    font-size: 0.72rem;
  }
</style>
