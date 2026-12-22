<script lang="ts">
  import type { PageData } from './$types';
  import '#lib/more/more.css';
  import { FileCheck2, FileSignature, Search } from '@lucide/svelte';
  import { tick } from 'svelte';
  import Results from '#lib/more/services/Results.svelte';
  import { verifyMessage } from 'ethers/hash';
  import { getAddress } from 'ethers/address';
  import { hexlify, toUtf8Bytes } from 'ethers/utils';
  import type { Wallet } from '#lib/contracts/interaction.ts';
  import { errorMessage } from '#lib/contracts/interaction.ts';
  import { goto } from '$app/navigation';
  import { short, age } from '#lib/format.ts';
  import { datetime } from '#lib/detail/format.ts';
  let { data }: { data: PageData } = $props();
  let mode = $state<'' | 'sign' | 'verify'>(''),
    address = $state(''),
    message = $state(''),
    signature = $state(''),
    error = $state(''),
    busy = $state(false);
  let proof = $state<{ address: string; message: string; signature: string } | null>(null);
  const verified = $derived(
    proof?.address === address && proof?.message === message && proof?.signature === signature,
  );
  let dialog: HTMLDialogElement;
  async function open(v: 'sign' | 'verify') {
    mode = v;
    proof = null;
    error = '';
    await tick();
    dialog.showModal();
  }
  async function run(action: () => Promise<void>) {
    busy = true;
    error = '';
    try {
      await action();
    } catch (e) {
      error = errorMessage(e);
    } finally {
      busy = false;
    }
  }
  function check() {
    if (!message.trim() || toUtf8Bytes(message).byteLength > 4096)
      throw new Error('Enter a message within 4096 UTF-8 bytes.');
    if (!/^0x[\da-f]{130}$/i.test(signature)) throw new Error('Enter a 65-byte signature.');
    const signer = verifyMessage(message, signature);
    if (getAddress(address) !== signer)
      throw new Error('The signature does not match this address and message.');
    proof = { address, message, signature };
  }
  async function sign() {
    const p = (window as Window & { ethereum?: Wallet }).ethereum;
    if (!p?.request) throw new Error('Open this page in a wallet-enabled browser.');
    if (!message.trim() || toUtf8Bytes(message).byteLength > 4096)
      throw new Error('Enter a message within 4096 UTF-8 bytes.');
    const accounts = await p.request({ method: 'eth_requestAccounts' });
    if (!Array.isArray(accounts) || !accounts[0])
      throw new Error('Select an account in your wallet.');
    address = getAddress(accounts[0]);
    const value = await p.request({
      method: 'personal_sign',
      params: [hexlify(toUtf8Bytes(message)), address],
    });
    if (typeof value !== 'string') throw new Error('Your wallet did not return a signature.');
    signature = value;
    check();
  }
  async function publish() {
    check();
    const r = await fetch('/verifiedSignatures/publish', {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ address, message, signature }),
    });
    const body = await r.json();
    if (!r.ok)
      throw new Error(body.error ?? body.message ?? 'Unable to publish the signed message.');
    await goto('/verifySig/' + body.id);
  }
</script>

<svelte:head><title>Verified Signatures | PopcatScan</title></svelte:head>
<section class="signature-banner">
  <div class="container signature-banner-inner">
    <div>
      <h1>Verified Signatures <span aria-hidden="true">✍️</span></h1>
      <p>Sign a message with your wallet or verify a signed message against its address.</p>
    </div>
    <div class="service-actions">
      <button class="more-button secondary" onclick={() => open('sign')}>
        <FileSignature size={16} /> Sign Message
      </button>
      <button class="more-button secondary" onclick={() => open('verify')}>
        <FileCheck2 size={16} /> Verify Signature
      </button>
    </div>
  </div>
</section>
<div class="container signature-content">
  <dialog
    bind:this={dialog}
    aria-labelledby="signature-action"
    onclose={() => {
      mode = '';
      proof = null;
    }}
  >
    {#if mode}
      <form
        class="more-card more-form service-form"
        onsubmit={(e) => {
          e.preventDefault();
          void run(async () => (mode === 'sign' ? sign() : check()));
        }}
      >
        <h2 id="signature-action">{mode === 'sign' ? 'Sign Message' : 'Verify Signature'}</h2>
        {#if mode === 'verify'}<label class="more-field">
            Address<input bind:value={address} required placeholder="0x…" disabled={busy} />
          </label>{/if}
        <label class="more-field">
          Message<textarea bind:value={message} required rows="4" maxlength="4096" disabled={busy}
          ></textarea>
        </label>
        {#if mode === 'verify'}<label class="more-field">
            Signature hash<input
              bind:value={signature}
              required
              placeholder="0x…"
              disabled={busy}
            />
          </label>{/if}
        <div class="service-actions">
          <button class="more-button" disabled={busy}>
            {mode === 'sign' ? 'Sign with wallet' : 'Verify'}
          </button><button
            type="button"
            class="more-button secondary"
            disabled={busy}
            onclick={() => {
              dialog.close();
            }}
          >
            Close
          </button>
        </div>
        {#if verified}
          <div class="verified">
            <strong>Signature verified</strong>
            <p>Signer <a href={'/address/' + address}>{address}</a></p>
            <p class="service-code">{signature}</p>
            <button
              type="button"
              class="more-button secondary"
              disabled={busy}
              onclick={() => run(publish)}
            >
              Publish signed message
            </button>
            <small>Publishing makes this message and signature publicly accessible.</small>
          </div>
        {/if}
        {#if error}<p class="more-error" role="alert">{error}</p>{/if}
      </form>{/if}
  </dialog>
  {#snippet heading()}
    <div class="signature-header">
      <h2>Published Verified Signatures</h2>
      <details class="signature-search">
        <summary aria-label="Search published signatures"><Search size={16} /></summary>
        <form method="GET" class="service-search">
          <input
            class="more-input"
            name="q"
            placeholder="Search by address or ID"
            aria-label="Search by address or ID"
            value={data.q}
          /><button class="more-button">Find</button>
        </form>
      </details>
    </div>
  {/snippet}
  {#if data.error}<p class="more-error" role="alert">{data.error}</p>{/if}
  {#if data.result}<Results
      {heading}
      columns={['ID', 'Age', 'Address', 'Message', 'Details']}
      result={data.result}
      path={data.path}
      empty="No published signatures match this search."
    >
      {#each data.result.items as r}<tr>
          <td>#{r.id}</td><td title={datetime(r.timestamp)}>{age(r.timestamp, data.now)}</td>
          <td>
            <a class="service-code" href={'/address/' + r.signer} title={r.signer}>
              {short(r.signer)}
            </a>
          </td>
          <td class="service-message">
            {r.message.length > 120 ? r.message.slice(0, 120) + '…' : r.message}
          </td>
          <td><a href={'/verifySig/' + r.id}>View Signature</a></td>
        </tr>{/each}
    </Results>{/if}
</div>

<style>
  .signature-banner {
    background-color: #102031;
    background-repeat: no-repeat;
    color: white;
    background-image: url('../../lib/contours.svg');
    background-position: right center;
    background-size: auto 330%;
  }
  .signature-banner-inner {
    display: flex;
    gap: 1.5rem;
    align-items: center;
    justify-content: space-between;
    padding-block: 2.5rem 5rem;
  }
  .signature-banner h1 {
    font-size: 1.25rem;
    margin: 0 0 0.27rem;
  }
  .signature-banner p {
    margin: 0;
    color: #c6d1df;
  }
  .signature-banner .more-button {
    background: #fff;
    color: #18222c;
    border-color: #fff;
    padding: 0.55rem 0.85rem;
  }
  .signature-content {
    position: relative;
    margin-top: -3rem;
    padding-bottom: 3.5rem;
    min-height: 52vh;
  }
  .signature-content :global(.services-results) {
    margin-top: 0;
    overflow: visible;
  }
  .signature-header {
    padding: 0.75rem 1rem;
    display: flex;
    align-items: center;
    justify-content: space-between;
    border-bottom: 1px solid var(--line);
  }
  .signature-header h2 {
    padding: 0;
  }
  .signature-search {
    position: relative;
  }
  .signature-search summary {
    display: grid;
    place-items: center;
    list-style: none;
    cursor: pointer;
    background: var(--tint);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 6px);
    width: 2rem;
    height: 2rem;
  }
  .signature-search summary::-webkit-details-marker {
    display: none;
  }
  .signature-search form {
    position: absolute;
    z-index: 2;
    top: calc(100% + 0.35rem);
    right: 0;
    background: var(--panel);
    padding: 0.65rem;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 7px);
    width: min(20rem, 80vw);
    box-shadow: var(--shadow);
    flex-wrap: nowrap;
  }
  dialog {
    width: min(34rem, 92vw);
    max-height: 85vh;
    color: var(--ink);
    background: var(--panel);
    border: 0;
    border-radius: var(--control-radius, 0.8rem);
    padding: 0;
    box-shadow: var(--popup-shadow, 0 0.5rem 2rem #10182833);
  }
  dialog::backdrop {
    background: #11182780;
  }
  dialog form {
    margin: 0;
  }
  @media (max-width: 700px) {
    .signature-banner-inner {
      flex-direction: column;
      text-align: center;
      gap: 0.5rem;
      padding-block: 2rem 4rem;
    }
    .signature-content {
      margin-top: -2rem;
    }
  }

  .verified {
    overflow-wrap: anywhere;
    background: var(--tint);
    padding: 1rem;
    border-radius: var(--control-radius, 0.5rem);
  }
  .verified strong {
    color: var(--green);
  }
  .verified p {
    margin: 0.55rem 0;
  }
  .verified small {
    display: block;
    margin-top: 0.5rem;
    color: var(--muted);
  }
  :global(:where([data-design='popcateum'])) {
    .signature-banner {
      background: var(--dot-grid), var(--cobalt);
    }
    .signature-banner p {
      color: var(--mint);
    }
    .signature-banner .more-button {
      background: var(--mint);
      color: var(--navy);
      border-color: var(--edge);
    }
  }
</style>
