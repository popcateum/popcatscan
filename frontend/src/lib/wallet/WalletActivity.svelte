<script lang="ts">
  import { Download, ListFilter } from '@lucide/svelte';
  import type { PageData } from '../../routes/address/[address]/$types';
  import NativeTransfers from '#lib/detail/NativeTransfers.svelte';
  import Pager from '#lib/detail/Pager.svelte';
  import TransactionTable from '#lib/detail/TransactionTable.svelte';
  import Empty from '#lib/detail/Empty.svelte';
  import Transfers from '#lib/assets/Activity.svelte';
  import Cell from '#lib/blockchain/Cell.svelte';
  import { views } from '#lib/blockchain/views.ts';
  import { age, datetime, num, short } from '#lib/detail/format.ts';
  import type { PageResult, Tx } from '#lib/types.ts';
  import WalletLedger from './WalletLedger.svelte';
  import WalletAssets from './WalletAssets.svelte';
  import ContractWorkspace from '#lib/detail/ContractWorkspace.svelte';
  import WalletAnalytics from './WalletAnalytics.svelte';

  let { data }: { data: PageData } = $props();
  const activity = $derived(data.activity);
  const base = $derived('/address/' + data.account.address);
  let absolute = $state(false);
  const labels = {
    all: 'All transactions',
    in: 'Incoming',
    out: 'Outgoing',
    self: 'Self-transfers',
  } as const;

  function exportPage(result: PageResult<Tx>) {
    const headers = [
      'Transaction hash',
      'Block',
      'UTC time',
      'From',
      'To',
      'Created contract',
      'Created token name',
      'Created token symbol',
      'Value (wei)',
      'Execution fee (wei)',
      'Status',
    ];
    const rows = result.items.map((tx) => [
      tx.hash,
      tx.blockNumber,
      new Date(tx.timestamp * 1000).toISOString(),
      tx.from,
      tx.to ?? '',
      tx.contractAddress ?? '',
      tx.contractTokenName ?? '',
      tx.contractTokenSymbol ?? '',
      tx.value,
      tx.gasPrice === null || tx.gasUsed === null ? '' : BigInt(tx.gasPrice) * BigInt(tx.gasUsed),
      tx.status === null ? 'Unknown' : tx.status ? 'Success' : 'Failed',
    ]);
    const csv = [headers, ...rows].map((row) => row.join(',')).join('\r\n') + '\r\n';
    const url = URL.createObjectURL(new Blob([csv], { type: 'text/csv;charset=utf-8' }));
    const link = document.createElement('a');
    link.href = url;
    link.download =
      data.account.address + '-transactions-' + data.direction + '-page-' + result.page + '.csv';
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
</script>

{#if data.tab === 'internal'}
  <section class="explorer-card" aria-label="Internal transactions">
    <form class="trace-form" method="GET" action={base} data-sveltekit-reset="false">
      <input type="hidden" name="tab" value="internal" />
      <label for="wallet-trace-height">Inspect block</label>
      <input
        type="text"
        inputmode="numeric"
        pattern="[0-9]+"
        id="wallet-trace-height"
        name="block"
        placeholder="Block number"
        value={data.block}
      />
      <button type="submit">Apply</button>
      {#if data.block}<a href={base + '?tab=internal'} data-sveltekit-reset="false">
          All indexed blocks
        </a>{/if}
    </form>
    {#if activity.kind === 'internal'}
      <div class="source-note" role="status">
        {activity.result.note}
        {#if activity.result.fromBlock != null && activity.result.toBlock != null}
          <span>
            Block {num(activity.result.fromBlock)}{activity.result.fromBlock !==
            activity.result.toBlock
              ? ' – ' + num(activity.result.toBlock)
              : ''}
          </span>
        {/if}
      </div>
      {#if activity.result.status === 'ready' || activity.result.status === 'partial'}
        <WalletLedger
          page={activity.result}
          label={activity.result.total === 1 ? 'internal call' : 'internal calls'}
          path={data.activityPath}
          empty="No matching internal calls in these blocks"
        >
          {#snippet head()}{#each views.txsInternal.columns as col}<th scope="col">
                {col.label}
              </th>{/each}{/snippet}
          {#snippet rows()}{#each activity.result.items as row, i}<tr>
                {#each views.txsInternal.columns as col}<td>
                    <Cell
                      {col}
                      {row}
                      now={data.now}
                      absolute={false}
                      rank={i + 1}
                      indexed={row.indexed !== false}
                    />
                  </td>{/each}
              </tr>{/each}{/snippet}
        </WalletLedger>
      {/if}
    {:else if activity.kind === 'error'}<Empty
        title="Unable to load internal transactions"
        body={activity.message}
      />{/if}
  </section>
{:else if activity.kind === 'native'}
  <section class="explorer-card" aria-label="EIP-7708 transfer logs">
    <div class="explorer-toolbar">
      <span><strong>{num(activity.result.total)}</strong> native transfer logs</span>
      <Pager {...activity.result} path={data.activityPath} />
    </div>
    <NativeTransfers result={activity.result} />
  </section>
{:else if activity.kind === 'transactions'}
  <TransactionTable
    result={activity.result}
    path={data.activityPath}
    now={data.now}
    address={data.account.address}
    heading=""
  >
    {#snippet tools()}
      <div class="tx-tools">
        <form method="GET" action={base} data-sveltekit-reset="false">
          {#if data.protocol}<input type="hidden" name="tab" value="transactions" />{/if}
          <ListFilter size={14} aria-hidden="true" />
          <select
            name="direction"
            aria-label="Transaction direction"
            value={data.direction}
            onchange={(event) => event.currentTarget.form?.requestSubmit()}
          >
            {#each Object.entries(labels) as [value, text]}<option {value}>{text}</option>{/each}
          </select>
          <noscript><button>Apply</button></noscript>
        </form>
        <button
          class="csv"
          type="button"
          disabled={!activity.result.items.length}
          onclick={() => exportPage(activity.result)}
        >
          <Download size={14} aria-hidden="true" /> Download page CSV
        </button>
      </div>
    {/snippet}
  </TransactionTable>
{:else if activity.kind === 'transfers'}
  <Transfers
    kind={activity.standard === 'ERC-20' ? 'tokens' : 'nfts'}
    wallet
    path={data.activityPath}
    filters={{
      address: data.account.address,
      standard: activity.standard,
      tokenId: '',
      days: '',
      tx: '',
      contract: '',
      q: '',
    }}
    transfers={activity.result}
    now={data.now}
  />
{:else if activity.kind === 'mined'}
  <section class="explorer-card" aria-label="Blocks produced">
    <WalletLedger
      page={activity.result}
      label={activity.result.total === 1 ? 'block produced' : 'blocks produced'}
      path={data.activityPath}
      empty="No indexed blocks produced by this address"
    >
      {#snippet head()}
        <th scope="col">Block</th><th scope="col">
          <button
            class="explorer-text-button"
            type="button"
            onclick={() => (absolute = !absolute)}
            title="Switch between age and UTC timestamp"
          >
            {absolute ? 'Date Time (UTC)' : 'Age'}
          </button>
        </th><th scope="col">Block Hash</th><th scope="col">Transactions</th><th scope="col">
          Gas Used
        </th><th scope="col">Gas Limit</th>
      {/snippet}
      {#snippet rows()}{#each activity.result.items as block (block.hash)}
          <tr>
            <td><a href={'/block/' + block.number}>{num(block.number)}</a></td>
            <td title={datetime(block.timestamp)}>
              {absolute ? datetime(block.timestamp) : age(block.timestamp, data.now)}
            </td>
            <td>
              <a class="explorer-code" title={block.hash} href={'/block/' + block.hash}>
                {short(block.hash)}
              </a>
            </td>
            <td>
              <a href={'/block/' + block.number + '#transactions'}>{num(block.transactionCount)}</a>
            </td>
            <td>{num(block.gasUsed)}</td><td>{num(block.gasLimit)}</td>
          </tr>
        {/each}{/snippet}
    </WalletLedger>
  </section>
{:else if activity.kind === 'analytics'}
  <WalletAnalytics stats={activity.stats} />
{:else if activity.kind === 'contract'}
  {#if activity.workspace.verifiedName || activity.workspace.implementation || data.profile?.accountType === 'contract' || data.account.tokenStandard}
    <ContractWorkspace address={data.account.address} path={base} data={activity.workspace} />
  {:else}<section class="explorer-card"><Empty title="No indexed contract source" /></section>{/if}
{:else if activity.kind === 'assets'}
  <WalletAssets profile={data.profile} />
{:else if activity.kind === 'error'}
  <section class="explorer-card">
    <Empty title="Unable to load this activity" body={activity.message} />
  </section>
{/if}

<style>
  .tx-tools,
  .tx-tools form,
  .csv,
  .trace-form {
    display: flex;
    gap: 0.45rem;
    align-items: center;
    flex-wrap: wrap;
  }
  .tx-tools form {
    position: relative;
  }
  .tx-tools form :global(svg) {
    position: absolute;
    left: 0.55rem;
    pointer-events: none;
    color: var(--muted);
  }
  .tx-tools select,
  .csv,
  .trace-form button,
  .trace-form input {
    padding: 0.38rem 0.65rem;
    background-color: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 0.4rem);
    color: var(--ink);
    font-size: 0.78rem;
    line-height: 1.45;
  }
  .tx-tools select {
    padding-inline: 1.75rem 2.25rem;
    cursor: pointer;
  }
  .csv:disabled {
    cursor: default;
    opacity: 0.55;
  }
  .csv:hover:enabled,
  .trace-form button:hover {
    background: var(--tint);
  }
  .trace-form,
  .source-note {
    padding: 0.85rem 1.25rem;
    font-size: 0.85rem;
  }
  .trace-form {
    border-bottom: 1px solid var(--line);
  }
  .trace-form input {
    width: 10rem;
    max-width: 100%;
  }
  .source-note {
    color: var(--muted);
  }
  .source-note span {
    display: block;
    font-size: 0.8rem;
    margin-top: 0.25rem;
  }
  :global(:where([data-design='popcateum'])) {
    .csv,
    .trace-form button {
      background: var(--tint);
      border: 2px solid;
      border-color: var(--edge);
      box-shadow: var(--key-shadow);
    }
  }
</style>
