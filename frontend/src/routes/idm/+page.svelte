<script lang="ts">
  import type { PageData } from './$types';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import Results from '#lib/more/services/Results.svelte';
  import { short, age } from '#lib/format.ts';
  import { datetime } from '#lib/detail/format.ts';
  import { getAddress } from 'ethers/address';
  import { hexlify, toQuantity, toUtf8Bytes } from 'ethers/utils';
  import { onDestroy } from 'svelte';
  import { checkWalletChain, errorMessage, type Wallet } from '#lib/contracts/interaction.ts';
  let compose = $state(false),
    recipient = $state(''),
    message = $state(''),
    busy = $state(false),
    notice = $state(''),
    txHash = $state('');
  const controller = new AbortController();
  onDestroy(() => controller.abort());
  let { data }: { data: PageData } = $props();
  async function send() {
    if (busy) return;
    busy = true;
    notice = '';
    txHash = '';
    try {
      const wallet = (window as Window & { ethereum?: Wallet }).ethereum;
      if (!wallet?.request) throw new Error('Open this page in a wallet-enabled browser.');
      const head = data.overview?.latestBlocks[0],
        chainId = data.overview?.chainId,
        genesisHash = data.genesisHash;
      if (data.overview?.dataMode !== 'live' || !head || !chainId || !genesisHash)
        throw new Error('The explorer cannot confirm the connected chain.');
      const to = getAddress(recipient.trim()),
        bytes = toUtf8Bytes(message);
      if (
        !message.trim() ||
        bytes.length > 8192 ||
        Array.from(message).some((c) => c.charCodeAt(0) < 32 && !['\t', '\r', '\n'].includes(c))
      )
        throw new Error('Enter readable text up to 8192 UTF-8 bytes.');
      const accounts = await wallet.request({ method: 'eth_requestAccounts' });
      if (!Array.isArray(accounts) || !accounts[0]) throw new Error('Select a wallet account.');
      const from = getAddress(accounts[0]);
      await checkWalletChain(
        wallet,
        { chainId, genesisHash },
        { blockNumber: head.number, blockHash: head.hash },
      );
      controller.signal.throwIfAborted();
      const hash = await wallet.request({
        method: 'eth_sendTransaction',
        params: [{ chainId: toQuantity(chainId), from, to, value: '0x0', data: hexlify(bytes) }],
      });
      if (typeof hash !== 'string' || !/^0x[\da-f]{64}$/i.test(hash))
        throw new Error('Your wallet did not return a transaction hash.');
      txHash = hash;
      compose = false;
      message = '';
    } catch (e) {
      notice = errorMessage(e);
    } finally {
      busy = false;
    }
  }
</script>

<ToolFrame
  title="Input Data Messages (IDM)"
  description="Read and send public UTF-8 messages recorded in transaction input data."
  sidebar={false}
>
  <div class="service-actions">
    <button
      class="more-button"
      aria-expanded={compose}
      disabled={busy}
      onclick={() => {
        compose = !compose;
        notice = '';
        txHash = '';
      }}
    >
      Write Message
    </button>
  </div>
  {#if compose}<form
      class="more-card more-form service-panel"
      onsubmit={(e) => {
        e.preventDefault();
        void send();
      }}
    >
      <h2>Send an onchain message</h2>
      <label class="more-field">
        Recipient address<input
          required
          pattern={'0x[0-9a-fA-F]{40}'}
          bind:value={recipient}
          disabled={busy}
          placeholder="0x…"
        />
      </label>
      <label class="more-field">
        Message<textarea rows="4" required bind:value={message} disabled={busy} maxlength="8192"
        ></textarea>
      </label>
      <span class="more-muted">Messages are public and require a network transaction fee.</span>
      <button class="more-button" disabled={busy}>Confirm in wallet</button>
    </form>{/if}
  {#if notice}<p class="more-error" role="alert">{notice}</p>{/if}
  {#if txHash}<p role="status">
      Message submitted. <a href={'/tx/' + txHash}>View transaction</a>
    </p>{/if}
  <form class="more-card service-form" method="GET">
    <div class="service-fields">
      <label class="more-field">
        From or To address<input
          name="address"
          placeholder="0x…"
          value={data.params.address ?? ''}
        />
      </label>
      <label class="more-field">
        Message contains<input
          name="q"
          placeholder="Search messages"
          value={data.params.q ?? ''}
          maxlength="256"
        />
      </label>
    </div>
    <div class="service-actions service-controls">
      <button class="more-button">Search</button><a class="more-button secondary" href="/idm">
        Reset
      </a>
    </div>
  </form>
  {#if data.error}<p class="more-error" role="alert">{data.error}</p>{/if}
  {#if data.result}<Results
      title="Latest Input Data Messages"
      columns={['Transaction Hash', 'Age', 'From', 'To', 'Message']}
      result={data.result}
      path={data.path}
    >
      {#each data.result.items as r}
        <tr>
          <td>
            <a class="service-code" href={'/tx/' + r.hash} title={r.hash}>{short(r.hash)}</a>
          </td><td title={datetime(r.timestamp)}>{age(r.timestamp, data.now)}</td>
          <td>
            <a class="service-code" href={'/address/' + r.from} title={r.from}>{short(r.from)}</a>
          </td>
          <td><a class="service-code" href={'/address/' + r.to} title={r.to}>{short(r.to)}</a></td>
          <td class="service-message">{r.message}</td>
        </tr>
      {/each}
    </Results>{/if}
</ToolFrame>
