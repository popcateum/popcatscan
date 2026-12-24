<script lang="ts">
  import { page } from '$app/state';
  import { CheckCircle2, ChevronLeft, ChevronRight, Clock3 } from '@lucide/svelte';
  import type { PageData } from './$types';
  import Frame from '#lib/detail/Frame.svelte';
  import TransactionTable from '#lib/detail/TransactionTable.svelte';
  import CopyButton from '#lib/detail/CopyButton.svelte';
  import ProtocolLinks from '#lib/detail/ProtocolLinks.svelte';
  import FieldLabel from '#lib/detail/FieldLabel.svelte';
  import RecordMore from '#lib/detail/RecordMore.svelte';
  import RecordNav from '#lib/detail/RecordNav.svelte';
  import { age, datetime, num, units } from '#lib/detail/format.ts';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import '#lib/detail/record.css';
  let { data }: { data: PageData } = $props();
  const b = $derived(data.block);
  const gasPercent = $derived(b.gasLimit > 0 ? (b.gasUsed / b.gasLimit) * 100 : 0);
  const path = $derived('/block/' + b.number);
  type Header = {
    slotNumber: string | null;
    blockAccessListHash: string | null;
    size: string | null;
    difficulty: string | null;
    totalDifficulty: string | null;
    extraData: string | null;
    stateRoot: string | null;
    transactionsRoot: string | null;
    receiptsRoot: string | null;
    nonce: string | null;
  };
  let header = $state<Header | null | undefined>();
  const slot = $derived(b.slotNumber ?? header?.slotNumber);
  const accessHash = $derived(b.blockAccessListHash ?? header?.blockAccessListHash);
  const roots = [
    ['stateRoot', 'State Root'],
    ['transactionsRoot', 'Transactions Root'],
    ['receiptsRoot', 'Receipts Root'],
    ['nonce', 'Nonce'],
  ] as const;
  $effect(() => {
    const hash = b.hash;
    header = undefined;
    if (showTx) return;
    if (data.overview?.dataMode === 'demo') {
      header = null;
      return;
    }
    const controller = new AbortController();
    fetch('/block/' + hash + '/header', { signal: controller.signal })
      .then((response) => (response.ok ? response.json() : null))
      .then((value) => {
        if (!controller.signal.aborted) header = value;
      })
      .catch(() => {
        if (!controller.signal.aborted) header = null;
      });
    return () => controller.abort();
  });
  const showTx = $derived(data.tab === 'transactions' || page.url.hash === '#transactions');
</script>

<svelte:head><title>Block #{b.number} | PopcatScan</title></svelte:head>
<Frame title="Block" subtitle={'#' + b.number} trail="Block Details">
  <RecordNav
    label="Block sections"
    items={[
      { text: 'Overview', href: path, active: !showTx },
      {
        text: 'Transactions (' + num(b.transactionCount) + ')',
        href: path + '?tab=transactions',
        active: showTx,
      },
    ]}
  />
  {#if showTx}
    <div id="transactions">
      <TransactionTable
        result={data.transactions}
        path={path + '?tab=transactions'}
        now={data.now}
        heading=""
      />
    </div>
  {:else}
    <section class="explorer-card" aria-label="Block overview">
      <dl class="explorer-rows record-fields">
        <div>
          <dt>
            <FieldLabel
              name="Block Height"
              help="The number of this block in the canonical chain."
            />
          </dt>
          <dd class="record-inline">
            <strong>{num(b.number)}</strong>
            {#if b.previousBlock != null}<a
                class="record-step"
                href={'/block/' + b.previousBlock}
                aria-label="Previous block"
                title="Previous block"
              >
                <ChevronLeft size={14} />
              </a>
            {:else}<span class="record-step" aria-disabled="true" aria-label="Previous block">
                <ChevronLeft size={14} />
              </span>{/if}
            {#if b.nextBlock != null}<a
                class="record-step"
                href={'/block/' + b.nextBlock}
                aria-label="Next block"
                title="Next block"
              >
                <ChevronRight size={14} />
              </a>
            {:else}<span class="record-step" aria-disabled="true" aria-label="Next block">
                <ChevronRight size={14} />
              </span>{/if}
          </dd>
        </div>
        <div>
          <dt>
            <FieldLabel name="Status" help="This block belongs to the indexed canonical chain." />
          </dt>
          <dd><span class="record-badge good"><CheckCircle2 size={13} /> Canonical</span></dd>
        </div>
        <div>
          <dt>
            <FieldLabel
              name="Timestamp"
              help="The time recorded in the block header, shown in UTC."
            />
          </dt>
          <dd>
            <Clock3 size={14} class="record-clock" />
            {age(b.timestamp, data.now)}
            <span class="explorer-muted">({datetime(b.timestamp)})</span>
          </dd>
        </div>
        <div>
          <dt>
            <FieldLabel
              name="Transactions"
              help="The number of top-level transactions included in this block."
            />
          </dt>
          <dd>
            <a class="record-badge" href={path + '?tab=transactions'}>
              {num(b.transactionCount)}
              {b.transactionCount === 1 ? 'transaction' : 'transactions'}
            </a> in this block
          </dd>
        </div>
        <ProtocolLinks kinds={b.protocols} query={String(b.number)} />
        <div class="explorer-row-rule">
          <dt>
            <FieldLabel
              name="Fee Recipient"
              help="The beneficiary address recorded in the block header."
            />
          </dt>
          <dd>
            <a class="explorer-code" href={'/address/' + b.miner}>{b.miner}</a>
            <CopyButton value={b.miner} label="recipient address" />
          </dd>
        </div>
        {#if header?.difficulty != null}<div>
            <dt>
              <FieldLabel name="Difficulty" help="Difficulty recorded in this block's header." />
            </dt>
            <dd>{BigInt(header.difficulty).toLocaleString('en-US')}</dd>
          </div>{/if}
        {#if header?.totalDifficulty != null}<div>
            <dt>Total Difficulty</dt>
            <dd>{BigInt(header.totalDifficulty).toLocaleString('en-US')}</dd>
          </div>{/if}
        {#if header?.size != null}<div>
            <dt><FieldLabel name="Size" help="The encoded size of this block in bytes." /></dt>
            <dd>{BigInt(header.size).toLocaleString('en-US')} bytes</dd>
          </div>{/if}
        <div class="explorer-row-rule">
          <dt>
            <FieldLabel name="Gas Used" help="Block capacity used. Amsterdam takes the larger of execution gas and state gas totals." />
          </dt>
          <dd>
            {num(b.gasUsed)} <span class="explorer-muted">({gasPercent.toFixed(2)}%)</span><span
              class="explorer-meter"
              aria-hidden="true"
            >
              <i style:width={Math.min(gasPercent, 100) + '%'}></i>
            </span>
          </dd>
        </div>
        {#if b.chargedGas != null && (slot != null || b.chargedGas !== b.gasUsed)}
          <div><dt>Gas Charged</dt><dd>{num(b.chargedGas)} across {num(b.transactionCount)} {b.transactionCount === 1 ? "transaction" : "transactions"}</dd></div>
        {/if}
        {#if slot != null}
          <div><dt>Beacon Slot</dt><dd>
            {#if data.overview?.chainId === 1213}
              <a href={'https://popcornscan.popcateum.org/blocks/' + slot}>{slot}</a>
            {:else}{slot}{/if} · Amsterdam
          </dd></div>
        {/if}
        {#if accessHash}
          <div><dt>Block Access List Hash</dt><dd>
            <span class="explorer-code">{accessHash}</span>
            <CopyButton value={accessHash} label="block access list hash"/>
            {#if data.overview?.chainId === 1213}<a href={'/block/' + b.hash + '/access-list'}>View access list</a>{/if}
          </dd></div>
        {/if}
        <div>
          <dt><FieldLabel name="Gas Limit" help="Maximum gas allowed in this block." /></dt>
          <dd>{num(b.gasLimit)}</dd>
        </div>
        {#if b.baseFeePerGas !== null}
          <div>
            <dt>
              <FieldLabel name="Base Fee Per Gas" help="Protocol base fee per unit of gas." />
            </dt>
            <dd>{units(b.baseFeePerGas, 9)} Gwei</dd>
          </div>
          <div>
            <dt>
              <FieldLabel
                name="Base Fee Total"
                help="Base fee per gas multiplied by the sum of receipt gas after refunds."
              />
            </dt>
            <dd>{#if b.chargedGas != null}{units((BigInt(b.baseFeePerGas) * BigInt(b.chargedGas)).toString(), 18)} {symbol}{:else}Receipts unavailable{/if}</dd>
          </div>
        {/if}
      </dl>
    </section>
    <RecordMore>
      <dl class="explorer-rows record-fields">
        <div>
          <dt><FieldLabel name="Hash" help="The unique hash of this block's header." /></dt>
          <dd>
            <span class="explorer-code">{b.hash}</span>
            <CopyButton value={b.hash} label="block hash" />
          </dd>
        </div>
        <div>
          <dt>
            <FieldLabel
              name="Parent Hash"
              help="The hash of the block immediately preceding this block."
            />
          </dt>
          <dd>
            {#if b.previousBlock != null}<a class="explorer-code" href={'/block/' + b.parentHash}>
                {b.parentHash}
              </a>{:else}<span class="explorer-code">{b.parentHash}</span>{/if}
            <CopyButton value={b.parentHash} label="parent hash" />
          </dd>
        </div>
        {#if header}
          {#each roots as [key, name]}{#if header[key] != null}<div>
                <dt>{name}</dt>
                <dd class="explorer-code">
                  {header[key]}
                  <CopyButton value={header[key]!} label={name.toLowerCase()} />
                </dd>
              </div>{/if}{/each}
          {#if header.extraData != null}<div>
              <dt>Extra Data</dt>
              <dd class="explorer-code">
                {header.extraData}
                <CopyButton value={header.extraData} label="extra data" />
              </dd>
            </div>{/if}
        {:else}
          <div>
            <dt>Node Header</dt>
            <dd class="explorer-muted">
              {header === undefined
                ? 'Loading additional header fields…'
                : 'Additional header fields unavailable'}
            </dd>
          </div>
        {/if}
        {#if b.baseFeePerGas === null}<div>
            <dt>Base Fee Per Gas</dt>
            <dd class="explorer-muted">Not present in this block header</dd>
          </div>{/if}
      </dl>
    </RecordMore>
  {/if}
</Frame>
