<script lang="ts">
  import ImagePicker from '#lib/assets/ImagePicker.svelte';
  import { onMount } from 'svelte';
  import { page } from '$app/state';
  import { Flag, LockKeyhole } from '@lucide/svelte';
  import Frame from '#lib/more/ToolFrame.svelte';
  import {
    evidenceImage,
    reasons,
    type ReportSummary,
    type Wallet,
  } from '#lib/reports/evidence.ts';
  import type { PageProps } from './$types';
  let { data }: PageProps = $props();
  const targetName = $derived(
    data.kind === 'nft' ? 'NFT item' : data.kind === 'collection' ? 'NFT collection' : data.kind,
  );
  const targetLink = $derived(
    data.kind === 'nft'
      ? '/nft/' + data.address + '/' + data.tokenId
      : (data.kind === 'contract' ? '/address/' : '/token/') + data.address,
  );
  let category = $state(''),
    description = $state(''),
    email = $state(''),
    url = $state(''),
    txHash = $state(''),
    block = $state(''),
    screenshot = $state(''),
    screenshotName = $state('');
  let busy = $state(false),
    imageBusy = $state(false),
    issue = $state(''),
    receipt = $state(''),
    account = $state(''),
    viewed = $state(false),
    reports = $state<ReportSummary[]>([]);
  let generation = 0;
  let ready = $state(false);
  let imageAttempt = 0;
  let signingWallet = '';
  let lastPage = '';
  $effect(() => {
    if (lastPage !== page.url.href) {
      lastPage = page.url.href;
      generation++;
      signingWallet = '';
      reports = [];
      account = '';
      viewed = false;
      receipt = '';
      issue = '';
      busy = false;
      imageBusy = false;
      category = data.category || '';
      description = '';
      email = '';
      url = '';
      txHash = '';
      block = '';
      screenshot = '';
      screenshotName = '';
    }
  });
  function wallet(): Wallet {
    const w = (window as Window & { ethereum?: Wallet }).ethereum;
    if (!w) throw Error('Open this page with an EVM wallet to sign.');
    return w;
  }
  onMount(() => {
    ready = true;
    let w: Wallet;
    try {
      w = wallet();
    } catch {
      return;
    }
    const clear = () => {
      if (!account && !signingWallet) return;
      signingWallet = '';
      generation++;
      account = '';
      viewed = false;
      reports = [];
      receipt = '';
      busy = false;
      issue = '';
    };
    w.on?.('accountsChanged', clear);
    w.on?.('chainChanged', clear);
    return () => {
      w.removeListener?.('accountsChanged', clear);
      w.removeListener?.('chainChanged', clear);
    };
  });
  async function call(action: string, payload: unknown) {
    const res = await fetch('/report/' + action, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify(payload),
    });
    const result = await res.json();
    if (!res.ok) throw Error(result.error || result.message || 'Request failed.');
    return result;
  }
  async function selectImage(file: File) {
    screenshotName = '';
    screenshot = '';
    issue = '';
    const attempt = ++imageAttempt;
    const id = generation;
    imageBusy = true;
    try {
      const img = await evidenceImage(file);
      if (id === generation && attempt === imageAttempt) {
        screenshot = img;
        screenshotName = file.name;
      }
    } catch (e) {
      if (id === generation && attempt === imageAttempt) {
        issue = e instanceof Error ? e.message : 'Cannot read screenshot.';
      }
    } finally {
      if (id === generation && attempt === imageAttempt) imageBusy = false;
    }
  }
  async function sign() {
    if (busy || imageBusy) return;
    busy = true;
    issue = '';
    const id = generation;
    try {
      const w = wallet();
      const accounts = (await w.request({ method: 'eth_requestAccounts' })) as string[];
      if (!accounts[0]) throw Error('No wallet account selected.');
      const chain = (await w.request({ method: 'eth_chainId' })) as string;
      if (!data.overview || BigInt(chain) !== BigInt(data.overview.chainId))
        throw Error('Switch your wallet to ' + data.chainName + ' and try again.');
      if (id !== generation) return;
      const a = accounts[0].toLowerCase();
      signingWallet = a;
      const draft = data.mine
        ? undefined
        : {
            target: { kind: data.kind, address: data.address, tokenId: data.tokenId },
            category,
            description,
            email,
            evidenceUrl: url,
            txHash,
            blockNumber: block === '' ? null : Number(block),
            screenshot,
            caseId: data.caseId,
          };
      const challenge = await call('challenge', {
        wallet: a,
        purpose: data.mine ? 'mine' : 'submit',
        draft,
      });
      const hex =
        '0x' +
        Array.from(new TextEncoder().encode(challenge.message), (b) =>
          b.toString(16).padStart(2, '0'),
        ).join('');
      const sig = await w.request({ method: 'personal_sign', params: [hex, a] });
      if (id !== generation) return;
      const response = await call(data.mine ? 'mine' : 'submit', {
        wallet: a,
        nonce: challenge.nonce,
        signature: sig,
        draft,
      });
      if (id !== generation) return;
      account = a;
      if (data.mine) {
        viewed = true;
        reports = response.items;
      } else {
        receipt = response.id;
      }
    } catch (e) {
      if (id === generation) issue = e instanceof Error ? e.message : 'Wallet signature failed.';
    } finally {
      if (id === generation) {
        busy = false;
        signingWallet = '';
      }
    }
  }
  function supplement(row: ReportSummary) {
    return (
      '/report?' +
      new URLSearchParams({
        kind: row.kind,
        address: row.address,
        tokenId: row.tokenId,
        category: row.category,
        case: row.id,
      })
    );
  }
</script>

<Frame
  title={data.mine
    ? 'My reports'
    : data.caseId
      ? 'Add evidence or request another review'
      : 'Report ' + targetName}
  sidebar={false}
>
  <section class="report-card more-card">
    {#if data.mine}
      <h2><LockKeyhole size={18} /> Wallet report history</h2>
      <p>
        Sign with the wallet that submitted your report to see its status and the reviewer's
        response.
      </p>
      <button class="more-button" disabled={busy || !ready} onclick={sign}>
        {busy ? 'Waiting for wallet…' : viewed ? 'Refresh reports' : 'Sign to view my reports'}
      </button>
      {#if viewed}
        <p class="wallet">{account}</p>
        {#each reports as row}<article>
            <strong>{reasons.find((r) => r[0] === row.category)?.[1] ?? row.category}</strong>
            <span class="badge">{row.status}</span>
            <p>{row.kind} · {row.address}{row.tokenId ? ' #' + row.tokenId : ''}</p>
            {#if row.result}<p>{row.result}</p>{/if}<a href={supplement(row)}>
              {row.status === 'resolved' || row.status === 'dismissed'
                ? 'Request another review'
                : 'Add evidence'}
            </a>
          </article>{:else}<p>This wallet has no reports on this network.</p>{/each}
      {/if}
    {:else if data.policy && !data.policy.reportsEnabled && !data.caseId}
      <h2>New reports are paused</h2>
      <p>You can still check your existing cases and add evidence.</p>
      <a href="/report?view=mine">My reports</a>
    {:else if receipt}
      <h2><Flag size={18} /> Report received</h2>
      <p>
        Your case ID is <code>{receipt}</code>. You can check its status or add evidence with the
        same wallet.
      </p>
      <a href="/report?view=mine">View my reports</a>
    {:else}
      <div class="heading">
        <h2><Flag size={18} /> {data.caseId ? 'Case evidence' : 'Community report'}</h2>
        <a href="/report?view=mine">My reports</a>
      </div>
      <p>
        {data.chainName} · {targetName}<br /><a href={targetLink} class="wallet">
          {data.address}{data.tokenId ? ' #' + data.tokenId : ''}
        </a>
      </p>
      <form
        class="more-form"
        onsubmit={(e) => {
          e.preventDefault();
          void sign();
        }}
      >
        <fieldset class="more-form" disabled={!ready || busy}>
          <label class="more-field">
            Reason<select
              aria-label="Reason"
              required
              bind:value={category}
              disabled={!!data.caseId}
            >
              <option value="">
                Choose a reason
              </option>{#each reasons.filter( (r) => (data.caseId ? r[0] === data.category : data.policy?.reportCategories.includes(r[0])) ) as r}<option
                  value={r[0]}
                >
                  {r[1]}
                </option>{/each}
            </select>
          </label>
          <label class="more-field">
            Details<textarea
              required
              minlength="5"
              maxlength="3000"
              rows="4"
              placeholder="What happened, and where did you see it?"
              bind:value={description}></textarea>
          </label>
          <details class="evidence">
            <summary>Supporting evidence and contact</summary>
            <label class="more-field">
              Transaction hash<input
                type="text"
                pattern={'0x[0-9a-fA-F]{64}'}
                placeholder="0x…"
                bind:value={txHash}
              />
            </label>
            <label class="more-field">
              Block number<input
                type="text"
                inputmode="numeric"
                pattern={'[0-9]{1,15}'}
                bind:value={block}
              />
            </label>
            <label class="more-field">
              Evidence link<input
                type="url"
                placeholder="https://"
                maxlength="2000"
                bind:value={url}
              />
            </label>
            <div class="screenshot-field">
              <ImagePicker
                label="Choose screenshot"
                accept="image/png,image/jpeg,image/webp"
                filename={screenshotName}
                onselect={selectImage}
              />
            </div>
            {#if screenshot}<img
                class="shot"
                alt="Evidence preview"
                src={'data:image/webp;base64,' + screenshot}
              />{/if}
            <label class="more-field">
              Contact email (optional)<input type="email" maxlength="254" bind:value={email} />
            </label>
          </details>
          <p class="muted">
            Your wallet signature confirms who submitted this report. Contact details are available
            to staff. Reviewers may examine the description and evidence, including through approved
            AI connections.
          </p>
          <button class="more-button" disabled={busy || imageBusy}>
            {busy
              ? 'Waiting for wallet…'
              : imageBusy
                ? 'Preparing screenshot…'
                : 'Sign and submit report'}
          </button>
        </fieldset>
      </form>
    {/if}
    {#if issue}<p class="more-error" role="alert">{issue}</p>{/if}
  </section>
</Frame>

<style>
  fieldset {
    min-width: 0;
    border: 0;
    padding: 0;
    margin: 0;
  }
  .report-card {
    max-width: 760px;
    margin-inline: auto;
    padding: clamp(16px, 3vw, 28px);
    overflow-wrap: anywhere;
  }
  .report-card h2,
  .heading {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .report-card h2 {
    font-size: 1.08rem;
    margin: 0;
  }
  .heading {
    justify-content: space-between;
  }
  .report-card p {
    font-size: 0.88rem;
    line-height: 1.6;
  }
  .wallet {
    font-family: ui-monospace, monospace;
  }
  .evidence {
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 12px;
  }
  .evidence summary {
    cursor: pointer;
    font-size: 0.87rem;
  }
  .evidence label,
  .screenshot-field {
    margin-top: 12px;
  }
  .shot {
    max-width: 200px;
    max-height: 140px;
  }
  .muted {
    color: var(--muted);
  }
  .report-card article {
    border-top: 1px solid var(--line);
    padding: 14px 0;
  }
  .badge {
    padding: 3px 8px;
    font-size: 0.75rem;
    background: var(--tint);
    border-radius: 5px;
  }
</style>
