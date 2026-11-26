<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { ChevronDown } from '@lucide/svelte';
  import { getAddress } from 'ethers/address';
  import { toQuantity } from 'ethers/utils';
  import {
    calldata,
    checkInterface,
    checkWalletChain,
    decodeOutputs,
    errorMessage,
    nativeValue,
    revertMessage,
    type ContractTarget,
    type Method,
    type Mode,
    type Output,
    type Wallet,
  } from '#lib/contracts/interaction.ts';

  let {
    method,
    abi,
    mode,
    target,
    wallet,
    account,
    from,
    symbol,
    number,
  }: {
    method: Method;
    abi: unknown[];
    mode: Mode;
    target: ContractTarget;
    wallet?: Wallet;
    account: string;
    from: string;
    symbol: string;
    number: number;
  } = $props();
  let inputs = $state<string[]>([]),
    amount = $state(''),
    fallback = $state('0x'),
    busy = $state(false);
  let error = $state(''),
    outputs = $state<Output[] | null>(null),
    atBlock = $state<number | null>(null);
  let hash = $state(''),
    status = $state(''),
    receiptPending = $state(false);
  const controller = new AbortController();
  let details: HTMLDetailsElement;
  onMount(() => {
    if (details.open) queryGetter();
  });
  onDestroy(() => controller.abort());

  async function read(data: string) {
    const sender = from.trim() ? getAddress(from.trim()) : undefined;
    const res = await fetch('/address/' + target.address + '/read-contract', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      signal: controller.signal,
      body: JSON.stringify({
        data,
        abiAddress: target.abiAddress,
        codeHash: target.codeHash,
        proxy: target.proxy,
        from: sender,
      }),
    });
    const body = await res.json().catch(() => ({}));
    if (!res.ok)
      throw new Error(revertMessage(abi, body.data, body.error || 'The contract query failed.'));
    outputs = decodeOutputs(method, body.result);
    atBlock = body.blockNumber;
  }
  async function write(data: string) {
    if (!wallet || !account) throw new Error('Connect your wallet before writing.');
    const provider = wallet;
    const sender = account;
    const value = method.payable ? nativeValue(amount) : undefined;
    const anchor = await checkInterface(target, controller.signal);
    await checkWalletChain(provider, target, anchor);
    const accounts = await provider.request({ method: 'eth_accounts' });
    if (
      !Array.isArray(accounts) ||
      String(accounts[0]).toLowerCase() !== sender.toLowerCase() ||
      account !== sender
    )
      throw new Error('Your wallet account changed. Reconnect before writing.');
    controller.signal.throwIfAborted();
    const tx = await provider.request({
      method: 'eth_sendTransaction',
      params: [
        {
          chainId: toQuantity(target.chainId),
          from: sender,
          to: target.address,
          data,
          ...(value && { value }),
        },
      ],
    });
    if (typeof tx !== 'string' || !/^0x[\da-f]{64}$/i.test(tx))
      throw new Error('The wallet did not return a transaction hash.');
    hash = tx;
    status = 'Pending';
    receiptPending = true;
  }
  async function run() {
    if (busy || (mode === 'write' && receiptPending)) return;
    busy = true;
    error = '';
    outputs = null;
    atBlock = null;
    try {
      const data = calldata(method, inputs, fallback, abi);
      if (mode === 'read') await read(data);
      else await write(data);
    } catch (err) {
      if (!controller.signal.aborted) error = errorMessage(err);
    } finally {
      busy = false;
    }
  }
  function queryGetter() {
    if (mode === 'read' && !method.inputs.length && outputs === null && !error) void run();
  }
  $effect(() => {
    const provider = wallet,
      tx = hash,
      chain = target.chainId,
      genesisHash = target.genesisHash;
    if (!provider || !tx || !receiptPending) return;
    let active = true,
      checking = false;
    async function poll() {
      if (checking || !active || !provider) return;
      checking = true;
      try {
        if (Number(await provider.request({ method: 'eth_chainId' })) !== chain) return;
        const genesis = (await provider.request({
          method: 'eth_getBlockByNumber',
          params: ['0x0', false],
        })) as { hash?: string } | null;
        if (genesis?.hash?.toLowerCase() !== genesisHash.toLowerCase()) return;
        const receipt = (await provider.request({
          method: 'eth_getTransactionReceipt',
          params: [tx],
        })) as { transactionHash?: string; status?: string; blockNumber?: string } | null;
        if (
          active &&
          receipt?.transactionHash?.toLowerCase() === tx.toLowerCase() &&
          receipt.blockNumber
        ) {
          status =
            receipt.status === '0x0'
              ? 'Reverted'
              : receipt.status === '0x1'
                ? 'Confirmed'
                : 'Mined';
          receiptPending = false;
        }
      } catch {
        /* The transaction link stays available while the wallet reconnects. */
      } finally {
        checking = false;
      }
    }
    void poll();
    const interval = window.setInterval(poll, 4000);
    return () => {
      active = false;
      clearInterval(interval);
    };
  });
</script>

<details
  bind:this={details}
  ontoggle={() => {
    if (details.open) queryGetter();
  }}
>
  <summary>
    <span class="label">{number}. {method.name}</span>
    <code>{method.selector || method.signature}</code>
    {#if method.payable}<small>payable</small>{/if}
    <ChevronDown size={16} class="chevron" />
  </summary>
  <div class="body">
    <p class="signature">{method.signature}</p>
    <form
      onsubmit={(e) => {
        e.preventDefault();
        void run();
      }}
    >
      {#each method.inputs as param, i}
        {@const complex = param.isArray() || param.isTuple()}
        <label>
          <span>{param.name || 'Argument ' + (i + 1)} <code>{param.format('sighash')}</code></span>
          {#if param.type === 'bool'}
            <select
              bind:value={inputs[i]}
              required
              aria-label={param.name || 'Argument ' + (i + 1)}
            >
              <option value="">Select true or false</option><option value="true">
                true
              </option><option value="false">false</option>
            </select>
          {:else if complex}
            <textarea
              bind:value={inputs[i]}
              rows="2"
              placeholder={param.format('full') + ' · JSON array'}
              required
              spellcheck="false"></textarea>
          {:else}
            <input
              bind:value={inputs[i]}
              required={param.type !== 'string'}
              placeholder={param.type}
              spellcheck="false"
              autocomplete="off"
            />
          {/if}
        </label>
      {/each}
      {#if method.kind === 'fallback'}<label>
          Calldata <input bind:value={fallback} placeholder="0x" spellcheck="false" />
        </label>{/if}
      {#if method.payable}<label>
          Payable amount ({symbol})
          <input bind:value={amount} placeholder="0" inputmode="decimal" />
        </label>{/if}
      <button type="submit" disabled={busy || (mode === 'write' && (!account || receiptPending))}>
        {busy
          ? mode === 'read'
            ? 'Querying…'
            : 'Awaiting wallet…'
          : mode === 'read'
            ? 'Query'
            : 'Write'}
      </button>
    </form>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    {#if outputs !== null}
      <div class="result" aria-live="polite">
        {#each outputs as out}
          <div class="output">
            <div><strong>{out.name}</strong> <code>{out.type}</code></div>
            {#if out.address}<a class="output-value" href={'/address/' + out.value}>{out.value}</a>
            {:else}<pre>{out.value === '' ? '""' : out.value}</pre>{/if}
          </div>
        {:else}<span>Call completed.</span>{/each}
        {#if atBlock !== null}<small>
            Read at <a href={'/block/' + atBlock}>block {atBlock.toLocaleString('en-US')}</a>
          </small>{/if}
      </div>
    {/if}
    {#if hash}<p class="transaction" role="status">
        <strong>{status}</strong> <a href={'/tx/' + hash}>{hash}</a>
      </p>{/if}
  </div>
</details>

<style>
  details {
    border: 1px solid var(--line);
    border-radius: 0.5rem;
    overflow: clip;
  }
  summary {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-height: 2.75rem;
    padding: 0.55rem 0.8rem;
    cursor: pointer;
    font-size: 0.86rem;
    list-style: none;
    background: var(--tint);
  }
  summary::-webkit-details-marker {
    display: none;
  }
  summary .label {
    overflow-wrap: anywhere;
    font-weight: 550;
  }
  summary code,
  summary small {
    font-size: 0.7rem;
    color: var(--muted);
  }
  summary code {
    border: 1px solid var(--line);
    border-radius: 0.25rem;
    padding: 0.08rem 0.25rem;
    background: var(--panel);
  }
  summary :global(.chevron) {
    margin-left: auto;
    flex: none;
    color: var(--muted);
  }
  details[open] summary {
    border-bottom: 1px solid var(--line);
  }
  details[open] summary :global(.chevron) {
    transform: rotate(180deg);
  }
  .body {
    padding: 0.9rem 1rem;
    font-size: 0.83rem;
  }
  .signature {
    margin: 0 0 0.85rem;
    font-family: monospace;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  form,
  label,
  .result {
    display: grid;
    gap: 0.65rem;
  }
  label {
    gap: 0.25rem;
    color: var(--ink);
    min-width: 0;
    overflow-wrap: anywhere;
  }
  label code,
  .output code {
    font-size: 0.76rem;
    color: var(--muted);
  }
  input,
  select,
  textarea,
  button {
    font: inherit;
    box-sizing: border-box;
  }
  input,
  select,
  textarea {
    max-width: 100%;
    width: 100%;
    padding: 0.45rem 0.6rem;
    border: 1px solid var(--line);
    border-radius: 0.4rem;
    background-color: var(--panel);
    color: var(--ink);
  }
  select {
    padding-right: 2rem;
  }
  textarea {
    resize: vertical;
  }
  button {
    border: 1px solid var(--primary);
    border-radius: 0.4rem;
    background: var(--primary);
    color: white;
    padding: 0.4rem 0.85rem;
    justify-self: start;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.6;
    cursor: default;
  }
  .error,
  .transaction {
    overflow-wrap: anywhere;
    margin: 0.75rem 0 0;
  }
  .error {
    color: var(--red, #b42318);
  }
  .result {
    margin-top: 0.9rem;
    padding: 0.75rem 0.85rem;
    background: var(--tint);
    border-radius: 0.4rem;
    min-width: 0;
  }
  .result small {
    color: var(--muted);
  }
  pre,
  .output-value {
    font: inherit;
    font-family: monospace;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    margin: 0.2rem 0 0;
  }
  .transaction strong {
    margin-right: 0.25rem;
  }
</style>
