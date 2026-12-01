<script lang="ts">
  import { page } from '$app/state';
  import { untrack } from 'svelte';
  import { Transaction } from 'ethers/transaction';
  import { formatEther } from 'ethers/utils';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import { errorMessage } from '#lib/contracts/interaction.ts';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import '#lib/more/devtools/devtools.css';
  let input = $state(untrack(() => page.url.searchParams.get('hex') ?? '')),
    tx = $state.raw<Transaction | null>(null),
    busy = $state(false),
    hash = $state(''),
    error = $state('');
  function clear() {
    tx = null;
    hash = '';
    error = '';
  }
  function review() {
    clear();
    try {
      if (!/^0x(?:[\da-f]{2})+$/i.test(input.trim()) || input.trim().length > 280000)
        throw Error('Enter complete signed transaction hex, up to 136 KiB.');
      const parsed = Transaction.from(input.trim());
      if (!parsed.isSigned() || !parsed.from) throw Error('A signed transaction is required.');
      if (!page.data.overview || page.data.overview.dataMode !== 'live')
        throw Error('A live network connection is required.');
      if (parsed.chainId === 0n || parsed.chainId !== BigInt(page.data.overview.chainId))
        throw Error('Transaction chain ID does not match this explorer.');
      tx = parsed;
    } catch (e) {
      error = errorMessage(e);
    }
  }
  async function send() {
    if (!tx || busy) return;
    busy = true;
    error = '';
    try {
      const res = await fetch('/pushTx/send', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ raw: input.trim() }),
      });
      const body = await res.json();
      if (!res.ok) throw Error(body.error ?? body.message ?? 'Transaction was declined.');
      if (body.hash?.toLowerCase() !== tx.hash?.toLowerCase())
        throw Error('The node returned a different transaction hash.');
      hash = body.hash;
      tx = null;
    } catch (e) {
      error = errorMessage(e);
    } finally {
      busy = false;
    }
  }
</script>

<ToolFrame
  title="Broadcast Signed Transaction"
  description={'Submit a signed raw transaction to ' + page.data.chainName + '.'}
>
  <section class="more-card dev-panel">
    <form
      onsubmit={(e) => {
        e.preventDefault();
        review();
      }}
    >
      <label>
        Enter signed transaction hex<textarea
          class="mono"
          required
          bind:value={input}
          disabled={busy}
          oninput={clear}
          placeholder="0x…"></textarea>
      </label>
      <div class="dev-actions">
        <button class="more-button" disabled={busy}>Review Transaction</button>
      </div>
    </form>
    {#if tx}<div class="confirm">
        <h2>Review Transaction</h2>
        <dl>
          <dt>From</dt>
          <dd>{tx.from}</dd>
          <dt>To</dt>
          <dd>{tx.to ?? 'Contract creation'}</dd>
          <dt>Value</dt>
          <dd>{formatEther(tx.value)} {symbol}</dd>
          <dt>Network</dt>
          <dd>{page.data.chainName} (Chain ID {tx.chainId.toString()})</dd>
          <dt>Nonce</dt>
          <dd>{tx.nonce}</dd>
          <dt>Hash</dt>
          <dd>{tx.hash}</dd>
        </dl>
        <button class="more-button" disabled={busy} onclick={send}>
          {busy ? 'Broadcasting…' : 'Send Transaction'}
        </button>
      </div>{/if}
    {#if error}<p class="more-error" role="alert">{error}</p>{/if}{#if hash}<p role="status">
        Transaction broadcast. <a href={'/tx/' + hash}>{hash}</a>
      </p>{/if}
  </section>
</ToolFrame>

<style>
  .confirm {
    border-top: 1px solid var(--line);
    margin-top: 1rem;
    padding-top: 1rem;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.5rem 1rem;
    font-size: 0.875rem;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
  }
</style>
