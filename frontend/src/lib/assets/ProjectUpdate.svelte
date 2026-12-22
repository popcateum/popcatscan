<script lang="ts">
  import ImagePicker from './ImagePicker.svelte';
  import { CircleCheck, Wallet } from '@lucide/svelte';
  import { onDestroy, untrack } from 'svelte';
  import type { Asset, TokenProfile } from './types';
  import { nameOf } from './format';
  import { convertProjectLogo, type ProjectLogo } from './project-logo';
  type Provider = { request(args: { method: string; params?: unknown[] }): Promise<unknown> };
  type Draft = {
    wallet: string;
    website: string;
    description: string;
    logoWebpBase64?: string;
    creationTxHash?: string;
  };
  type Challenge = { message: string; nonce: string; expiresAt: string | number };
  let {
    asset,
    profile,
    live,
    chain,
  }: { asset: Asset; profile: TokenProfile | null; live: boolean; chain: number | null } = $props();
  const path = $derived('/token/' + asset.address);
  let website = $state(untrack(() => profile?.website ?? ''));
  let description = $state(untrack(() => profile?.description ?? ''));
  let wallet = $state(''),
    creationTxHash = $state('');
  let signature = $state(''),
    error = $state('');
  let draft = $state<Draft>(),
    challenge = $state<Challenge>(),
    receipt = $state('');
  let busy = $state(false);
  let filename = $state('');
  let logo = $state.raw<ProjectLogo>();
  let converting = $state(false);
  let imageError = $state('');
  let conversion: AbortController | undefined;
  onDestroy(() => conversion?.abort());

  async function selectLogo(file?: File) {
    conversion?.abort();
    filename = file?.name ?? '';
    logo = undefined;
    imageError = '';
    error = '';
    converting = !!file;
    if (!file) return;
    const controller = new AbortController();
    conversion = controller;
    try {
      const converted = await convertProjectLogo(file, controller.signal);
      if (!controller.signal.aborted) logo = converted;
    } catch (e) {
      if (!controller.signal.aborted)
        imageError = e instanceof Error ? e.message : 'Unable to convert this image.';
    } finally {
      if (!controller.signal.aborted) converting = false;
    }
  }

  function provider(): Provider {
    const p = (window as Window & { ethereum?: Provider }).ethereum;
    if (!p?.request)
      throw new Error(
        'Open a wallet-enabled browser, or enter the signer address and paste its signature.',
      );
    return p;
  }
  async function account() {
    const p = provider();
    const accounts = await p.request({ method: 'eth_requestAccounts' });
    const chainId = await p.request({ method: 'eth_chainId' });
    if (typeof chainId !== 'string' || Number(chainId) !== chain)
      throw new Error('Switch your wallet to chain ID ' + chain + ' and try again.');
    if (!Array.isArray(accounts) || !/^0x[\da-f]{40}$/i.test(accounts[0]))
      throw new Error('Select a wallet account.');
    return String(accounts[0]).toLowerCase();
  }
  async function run(action: () => Promise<void>) {
    if (busy) return;
    error = '';
    busy = true;
    try {
      await action();
    } catch (e) {
      error = e instanceof Error ? e.message : 'Request failed. Please try again.';
    } finally {
      busy = false;
    }
  }
  async function post<T>(action: string, payload: unknown): Promise<T> {
    const res = await fetch(path + '/update/' + action, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(payload),
    });
    const body = await res.json().catch(() => ({}));
    if (!res.ok) throw new Error(body.error || body.message || 'Unable to submit this request.');
    return body;
  }
  async function prepare() {
    if (converting || imageError) return;
    const fields = {
      wallet: wallet.trim(),
      website: website.trim(),
      description: description.trim(),
      logoWebpBase64: logo?.base64,
      creationTxHash: creationTxHash.trim() || undefined,
    };
    const proof = await post<Challenge>('challenge', fields);
    draft = fields;
    challenge = proof;
    signature = '';
  }
  async function send(signed: string) {
    if (!challenge || !draft) return;
    const result = await post<{ id: number | string }>('submissions', {
      ...draft,
      nonce: challenge.nonce,
      signature: signed.trim(),
    });
    receipt = String(result.id);
  }
  async function sign() {
    if (!challenge || !draft) return;
    const signer = await account();
    if (signer !== draft.wallet.toLowerCase())
      throw new Error('Select the wallet used for this request, or paste its signature below.');
    const bytes = new TextEncoder().encode(challenge.message);
    const hex = '0x' + Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
    const signed = await provider().request({ method: 'personal_sign', params: [hex, signer] });
    if (typeof signed !== 'string') throw new Error('Your wallet did not return a signature.');
    await send(signed);
  }
</script>

{#snippet preview(image: ProjectLogo)}
  <div class="logo-preview">
    <img
      src={'data:image/webp;base64,' + image.base64}
      alt="Converted project logo"
      width="56"
      height="56"
    />
    <span>
      {filename}<small>
        WebP · {image.side} × {image.side} · {Math.ceil(image.bytes / 1024)} KiB
      </small>
    </span>
  </div>
{/snippet}

<section class="explorer-card profile-form">
  <a class="project" href={path}>{nameOf(asset)} <span>{asset.address}</span></a>
  {#if receipt}
    <h2><CircleCheck size={19} /> Submitted for review</h2>
    <p>
      Request <a href={path + '/update?request=' + receipt}>{receipt}</a> is pending. Approved changes
      will appear on the token page.
    </p>
  {:else if !live}
    <h2>Project submissions require a live chain connection</h2>
  {:else if challenge}
    <h2>Sign the profile update</h2>
    <p>
      Review the message and sign it with the authorized wallet. Signing this message costs no gas.
    </p>
    {#if draft}<dl>
        {#if draft.website}<dt>Official website</dt>
          <dd>{draft.website}</dd>{/if}
        {#if draft.description}<dt>Project description</dt>
          <dd>{draft.description}</dd>{/if}
        {#if draft.logoWebpBase64 && logo}<dt>Project logo</dt>
          <dd>{@render preview(logo)}</dd>{/if}
      </dl>{/if}
    <pre>{challenge.message}</pre>
    <div class="actions">
      <button type="button" class="primary" disabled={busy} onclick={() => run(sign)}>
        Sign and submit
      </button>
      <button
        type="button"
        disabled={busy}
        onclick={() => {
          challenge = undefined;
          signature = '';
          error = '';
        }}
      >
        Edit request
      </button>
    </div>
    <details>
      <summary>Use a signature from another wallet</summary>
      <form
        onsubmit={(e) => {
          e.preventDefault();
          void run(() => send(signature));
        }}
      >
        <label>
          Message signature<input
            required
            pattern="0x[0-9a-fA-F]+"
            bind:value={signature}
            placeholder="0x…"
          />
        </label>
        <button disabled={busy}>Submit signature</button>
      </form>
    </details>
  {:else}
    <h2>Project profile</h2>
    <p>
      Submit a project logo, official website or description for review. Use the contract owner,
      administrator or eligible deployment wallet.
    </p>
    <form
      onsubmit={(e) => {
        e.preventDefault();
        void run(prepare);
      }}
    >
      <label>
        Authorized wallet
        <span class="wallet">
          <input required pattern={'0x[0-9a-fA-F]{40}'} bind:value={wallet} placeholder="0x…" />
          <button
            disabled={busy}
            type="button"
            onclick={() =>
              run(async () => {
                wallet = await account();
              })}
          >
            <Wallet size={15} /> Connect wallet
          </button>
        </span>
      </label>
      <label>
        Official website<input
          type="url"
          maxlength="512"
          placeholder="https://"
          bind:value={website}
        />
      </label>
      <label>
        Project description<textarea rows="3" maxlength="1000" bind:value={description}></textarea>
      </label>
      <div class="logo-field">
        <div class="logo-label">
          <span>Project logo</span>
          <ImagePicker
            label="Choose project logo"
            disabled={busy}
            accept="image/png,image/jpeg,image/gif,image/webp,.png,.jpg,.jpeg,.gif,.webp"
            onselect={selectLogo}
            filename={logo ? '' : filename}
            describedBy="logo-help"
          />
          <small id="logo-help">
            Choose a PNG, JPEG, GIF or WebP up to 10 MiB. Images are fitted to a square WebP.
            Animated images use the first frame.
          </small>
        </div>
        {#if filename}
          <div class="logo-selection">
            {#if converting}<small role="status">Converting image…</small>
            {:else if logo}{@render preview(logo)}{/if}
            <button type="button" disabled={busy} onclick={() => void selectLogo()}>
              Remove selection
            </button>
          </div>
        {/if}
        {#if imageError}<p class="error" role="alert">{imageError}</p>{/if}
      </div>
      <details>
        <summary>Deployment transaction</summary>
        <label>
          Creation transaction hash<input
            pattern={'0x[0-9a-fA-F]{64}'}
            bind:value={creationTxHash}
            placeholder="0x…"
          />
          <small>
            Use this for a direct deployment when the contract exposes no ownership or admin role.
          </small>
        </label>
      </details>
      <button class="primary" disabled={busy || converting || !!imageError}>
        Review signing message
      </button>
    </form>
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
</section>

<style>
  .profile-form {
    max-width: 48rem;
    margin: 0 auto 2rem;
    padding: clamp(1rem, 3vw, 2rem);
    font-size: 0.88rem;
  }
  .project {
    display: flex;
    flex-wrap: wrap;
    gap: 0.45rem;
    align-items: center;
    border-bottom: 1px solid var(--line);
    padding-bottom: 1rem;
    margin-bottom: 1.25rem;
  }
  .project span,
  pre {
    font-family: monospace;
    overflow-wrap: anywhere;
  }
  .project span,
  p,
  small {
    color: var(--muted);
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 1.05rem;
    margin: 0 0 0.5rem;
  }
  p {
    margin: 0.35rem 0 1rem;
  }
  form,
  label {
    display: grid;
    gap: 0.4rem;
  }
  form {
    gap: 1rem;
  }
  input,
  textarea,
  pre {
    box-sizing: border-box;
    min-width: 0;
    width: 100%;
    padding: 0.65rem 0.75rem;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 0.5rem);
    font: inherit;
    background: var(--panel);
    color: var(--ink);
  }
  pre {
    white-space: pre-wrap;
    font-family: monospace;
    background: var(--tint);
  }
  textarea {
    resize: vertical;
  }
  .wallet,
  .actions,
  .logo-selection,
  .logo-preview {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
  .logo-label {
    display: grid;
    gap: 0.4rem;
  }
  .logo-field {
    display: grid;
    gap: 0.5rem;
  }
  .logo-selection,
  .logo-preview {
    align-items: center;
  }
  .logo-preview {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .logo-preview img {
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 0.4rem);
    background: var(--panel);
  }
  .logo-preview small {
    display: block;
  }
  .wallet input {
    flex: 1 1 12rem;
  }
  button {
    display: inline-flex;
    justify-content: center;
    align-items: center;
    gap: 0.4rem;
    justify-self: start;
    background: var(--panel);
    color: var(--ink);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 0.5rem);
    padding: 0.6rem 0.9rem;
    cursor: pointer;
  }
  button.primary {
    background: var(--primary);
    border-color: var(--primary);
    color: white;
  }
  button:disabled {
    cursor: wait;
    opacity: 0.65;
  }
  small {
    font-weight: 400;
  }
  details {
    margin-top: 0.5rem;
  }
  summary {
    cursor: pointer;
    color: var(--primary);
    margin-bottom: 0.4rem;
  }
  .error {
    color: #b42318;
    margin: 1rem 0 0;
  }
  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: 0.4rem 1rem;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  :global(:where([data-design='popcateum'])) {
    summary {
      color: var(--blue);
    }
    .error {
      color: var(--red);
    }
  }
</style>
