<script lang="ts">
  import { page } from '$app/state';
  import { ArrowRightLeft, Box, Clock3 } from '@lucide/svelte';
  import NativeTransfers from '#lib/detail/NativeTransfers.svelte';
  import AssetEvents from '#lib/detail/AssetEvents.svelte';
  import ProtocolLinks from '#lib/detail/ProtocolLinks.svelte';
  import type { PageData } from './$types';
  import Frame from '#lib/detail/Frame.svelte';
  import CopyButton from '#lib/detail/CopyButton.svelte';
  import PnsName from '#lib/PnsName.svelte';
  import Status from '#lib/detail/Status.svelte';
  import FieldLabel from '#lib/detail/FieldLabel.svelte';
  import RecordMore from '#lib/detail/RecordMore.svelte';
  import RecordNav from '#lib/detail/RecordNav.svelte';
  import { age, createdTokenLabel, datetime, method, num, short, units } from '#lib/detail/format.ts';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import '#lib/detail/record.css';
  let { data }: { data: PageData } = $props();
  const tx = $derived(data.tx);
  const tokenLabel = $derived(createdTokenLabel(tx));
  const fee = $derived(
    tx.gasUsed !== null && tx.gasPrice !== null
      ? (BigInt(tx.gasUsed) * BigInt(tx.gasPrice)).toString()
      : null,
  );
  const confirmations = $derived(
    data.overview?.latestBlock == null ? null : data.overview.latestBlock - tx.blockNumber + 1,
  );
  const path = $derived('/tx/' + tx.hash);
  const nativeOpen = $derived(data.native.total > 0 && page.url.searchParams.get('tab') === 'native');
  const eventsOpen = $derived(
    data.events.total > 0 &&
      (page.url.searchParams.get('tab') === 'transfers' || page.url.hash === '#eventlog'),
  );
  const action = $derived(
    !tx.to ? 'Create contract' : method(tx) === 'Transfer' ? 'Transfer' : 'Call',
  );
</script>

<svelte:head><title>Transaction {tx.hash} | PopcatScan</title></svelte:head>
<Frame title="Transaction Details" trail="Transaction Details">
  <RecordNav
    label="Transaction sections"
    items={[
      { text: 'Overview', href: path, active: !eventsOpen && !nativeOpen },
      ...(data.native.total ? [{text: 'Native ' + symbol + ' Transfers (' + num(data.native.total) + ')',href:path+'?tab=native',active:nativeOpen}] : []),
      ...(data.events.total
        ? [
            {
              text: 'Token Transfers (' + num(data.events.total) + ')',
              href: path + '?tab=transfers',
              active: eventsOpen,
            },
          ]
        : []),
    ]}
  />
  {#if nativeOpen}
    <section class="explorer-card">
      <NativeTransfers result={data.native}/>
      {#if data.native.total > data.native.items.length}
        <div class="explorer-toolbar"><a href={'/native-transfers?tx=' + tx.hash}>View all native transfers</a></div>
      {/if}
    </section>
  {:else if eventsOpen}
    <AssetEvents events={data.events} filter="tx" subject={tx.hash} />
  {:else}
    <section class="explorer-card action" aria-label="Transaction action">
      <span class="action-icon"><ArrowRightLeft size={19} /></span>
      <div>
        <h2>Transaction Action</h2>
        <p>
          <strong>{action}</strong>
          {#if tx.systemLabel} · {tx.systemLabel}{/if}
          {#if action === 'Transfer' || tx.value !== '0'}
            <b>{units(tx.value, 18)} {symbol}</b>{/if}
          from
          <a class="explorer-code" href={'/address/' + tx.from} title={tx.from}>{short(tx.from)}</a>
          {#if tx.to}
            to <a class="explorer-code" href={'/address/' + tx.to} title={tx.to}>
              {short(tx.to)}
            </a>
          {:else if tx.contractAddress}
            at <a class="explorer-code" href={'/address/' + tx.contractAddress} title={tx.contractAddress}>
              {tokenLabel ?? short(tx.contractAddress)}
            </a>{/if}
        </p>
      </div>
    </section>
    <section class="explorer-card" aria-label="Transaction overview">
      <dl class="explorer-rows record-fields">
        <div>
          <dt>
            <FieldLabel
              name="Transaction Hash"
              help="The unique identifier of this signed transaction."
            />
          </dt>
          <dd>
            <span class="explorer-code">{tx.hash}</span>
            <CopyButton value={tx.hash} label="transaction hash" />
          </dd>
        </div>
        <div>
          <dt>
            <FieldLabel
              name="Status"
              help="Execution result reported by the transaction receipt."
            />
          </dt>
          <dd><Status value={tx.status} /></dd>
        </div>
        <div>
          <dt>
            <FieldLabel
              name="Block"
              help="The canonical block that includes this transaction. Confirmations use the latest indexed height."
            />
          </dt>
          <dd class="record-inline">
            <Box size={14} class="record-clock" /><a href={'/block/' + tx.blockNumber}>
              {num(tx.blockNumber)}
            </a>{#if confirmations !== null && confirmations > 0}<span class="record-badge">
                {num(confirmations)} Block {confirmations === 1 ? 'Confirmation' : 'Confirmations'}
              </span>{/if}
          </dd>
        </div>
        <div>
          <dt>
            <FieldLabel
              name="Timestamp"
              help="The time recorded in the block containing this transaction."
            />
          </dt>
          <dd>
            <Clock3 size={14} class="record-clock" />
            {age(tx.timestamp, data.now)}
            <span class="explorer-muted">({datetime(tx.timestamp)})</span>
          </dd>
        </div>
        <ProtocolLinks kinds={tx.protocols} query={tx.hash} />
        <div class="explorer-row-rule">
          <dt><FieldLabel name="From" help="The sender who signed the transaction." /></dt>
          <dd>
            <a class="explorer-code" href={'/address/' + tx.from}>{tx.from}</a>
            <CopyButton value={tx.from} label="sender address" />
            <PnsName address={tx.from} mode="detail" />
          </dd>
        </div>
        <div>
          <dt>
            <FieldLabel name="To" help="The recipient address, or the contract created by this transaction." />
          </dt>
          <dd>
            {#if tx.to}<a class="explorer-code" href={'/address/' + tx.to}>{tx.to}</a>
              <CopyButton value={tx.to} label="recipient address" />
              <PnsName address={tx.to} mode="detail" />
            {:else if tx.contractAddress}
              [ <a class="explorer-code" href={'/address/' + tx.contractAddress}>{tx.contractAddress}</a> Created ]
              <CopyButton value={tx.contractAddress} label="created contract address" />
              {#if tokenLabel}<span>· {tokenLabel}</span>{/if}
            {:else}Contract creation{/if}
          </dd>
        </div>
        <div class="explorer-row-rule">
          <dt><FieldLabel name="Value" help="Native currency attached to the transaction." /></dt>
          <dd><strong>{units(tx.value, 18)} {symbol}</strong></dd>
        </div>
        <div>
          <dt>
            <FieldLabel
              name="Transaction Fee"
              help="Gas consumed multiplied by the effective gas price."
            />
          </dt>
          <dd>{fee === null ? 'Unavailable' : units(fee, 18) + ' ' + symbol}</dd>
        </div>
        <div>
          <dt>
            <FieldLabel name="Gas Price" help="Price per unit of gas for this transaction." />
          </dt>
          <dd>
            {tx.gasPrice === null ? 'Unavailable' : units(tx.gasPrice, 9) + ' Gwei'}
            {#if tx.gasPrice !== null}<span class="explorer-muted">
                ({units(tx.gasPrice, 18)}
                {symbol})
              </span>{/if}
          </dd>
        </div>
        {#if data.events.total}<div>
            <dt>Token Transfers</dt>
            <dd>
              <a href={path + '?tab=transfers'}>
                {num(data.events.total)} indexed {data.events.total === 1
                  ? 'transfer'
                  : 'transfers'}
              </a>
            </dd>
          </div>{/if}
      </dl>
    </section>
    <RecordMore>
      <dl class="explorer-rows record-fields">
        <div>
          <dt>
            <FieldLabel
              name="Gas Limit & Usage by Txn"
              help="The gas allowance followed by actual consumption from the receipt."
            />
          </dt>
          <dd>
            {num(tx.gas)} <span class="explorer-muted">/</span>
            {tx.gasUsed === null ? 'Unavailable' : num(tx.gasUsed)}
            {#if tx.gasUsed !== null && tx.gas > 0}<span class="explorer-muted">
                ({((100 * tx.gasUsed) / tx.gas).toFixed(2)}%)
              </span>{/if}
          </dd>
        </div>
        <div>
          <dt>Position in Block</dt>
          <dd>{num(tx.transactionIndex)}</dd>
        </div>
        <div>
          <dt>Method</dt>
          <dd><span class="explorer-method">{method(tx)}</span></dd>
        </div>
        <div>
          <dt>Input Data</dt>
          <dd>
            <div class="input-heading">
              {num(Math.max(0, Math.floor((tx.input.length - 2) / 2)))} bytes <CopyButton
                value={tx.input || '0x'}
                label="input data"
              />
            </div>
            <pre>{tx.input || '0x'}</pre>
          </dd>
        </div>
      </dl>
    </RecordMore>
  {/if}
</Frame>

<style>
  .action {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 1rem 1.25rem;
    margin-bottom: 0.3rem;
  }
  .action-icon {
    display: grid;
    place-items: center;
    width: 2.5rem;
    height: 2.5rem;
    border-radius: var(--control-radius, 0.65rem);
    background: var(--tint);
    color: var(--muted);
    flex: none;
  }
  .action h2,
  .input-heading {
    color: var(--muted);
    font-weight: 500;
    font-size: 0.74rem;
  }
  .action p {
    font-size: 0.91rem;
    margin-top: 0.15rem;
  }
  .action strong,
  .action b {
    font-weight: 590;
  }
  pre {
    padding: 0.8rem 1rem;
    background: var(--paper);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 0.5rem);
    max-height: 14rem;
    overflow: auto;
    white-space: pre-wrap;
    word-break: break-all;
    margin: 0.35rem 0 0;
    font-size: 0.79rem;
  }
  :global(:where([data-design='popcateum'])) {
    .action {
      margin-bottom: 1rem;
    }
    .action-icon {
      background: var(--pink);
      color: var(--navy);
      border: 1px solid var(--navy);
      box-shadow: 2px 2px var(--navy);
    }
    .action p {
      overflow-wrap: anywhere;
    }
  }
</style>
