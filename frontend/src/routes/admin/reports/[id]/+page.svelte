<script lang="ts">
  import type { PageData } from './$types';
  import Decision from '#lib/admin/Decision.svelte';
  import { label, formatDate } from '#lib/admin/client.ts';
  let { data }: { data: PageData } = $props();
  const item = $derived(data.item);
</script>

<svelte:head><title>Report details | PopcatScan</title></svelte:head>
<a href="/admin/reports">← Report center</a>
<div class="adm-page-head">
  <h1>{label(item.category)} report</h1>
  <span class="adm-badge">{label(item.status)}</span>
</div>
<div class="adm-stack">
  <section class="adm-card">
    <h2>Reported {label(item.kind).toLowerCase()}</h2>
    <dl class="adm-dl">
      <dt>Address</dt>
      <dd>
        <a
          class="adm-mono"
          href={item.kind === 'nft'
            ? '/nft/' + item.address + '/' + item.tokenId
            : item.kind === 'contract'
              ? '/address/' + item.address
              : '/token/' + item.address}
        >
          {item.address}{item.tokenId ? ' #' + item.tokenId : ''}
        </a>
      </dd>
      <dt>Received</dt>
      <dd>{formatDate(item.createdAt)}</dd>
      <dt>Assigned to</dt>
      <dd>{item.assignee ?? 'Unassigned'}</dd>
      {#if item.action}<dt>Current action</dt>
        <dd>
          {label(item.action)}
          {item.actionUntil ? 'until ' + formatDate(item.actionUntil) : ''}
        </dd>{/if}
    </dl>
  </section>
  <div class="adm-pair">
    {#each [['At submission', item.snapshot], ['Current record', item.current]] as part}
      <section class="adm-card">
        <h2>{part[0]}</h2>
        {#if part[1]?.image}<img
            class="adm-image"
            src={part[1].image}
            alt="Project at review"
          />{/if}
        <p><strong>{part[1]?.name ?? '—'}</strong></p>
        <p>{part[1]?.description ?? ''}</p>
        <p class="adm-mono">{part[1]?.website ?? ''}</p>
        {#if part[1]?.block}<small class="adm-muted">Block {part[1].block}</small>{/if}
      </section>{/each}
  </div>
  <section class="adm-card">
    <h2>Reporter evidence</h2>
    {#each item.evidence as e}<article>
        <p>{e.description}</p>
        <dl class="adm-dl">
          <dt>Wallet</dt>
          <dd class="adm-mono">{e.wallet}</dd>
          {#if e.walletVerified}<dt>Wallet verification</dt>
            <dd>{e.proofMethod} · {formatDate(e.verifiedAt)}</dd>{/if}{#if e.email}<dt>Contact</dt>
            <dd>{e.email}</dd>{/if}
          {#if e.txHash}<dt>Transaction</dt>
            <dd><a href={'/tx/' + e.txHash}>{e.txHash}</a></dd>{/if}{#if e.url}<dt>Evidence URL</dt>
            <dd class="adm-mono">{e.url}</dd>{/if}
          {#if e.blockNumber != null}<dt>Block</dt>
            <dd>{e.blockNumber}</dd>{/if}
          <dt>Received</dt>
          <dd>{formatDate(e.submittedAt)}</dd>
        </dl>
        {#if e.screenshot}<img
            class="adm-image"
            alt="Reporter evidence"
            src={e.screenshot}
          />{:else if e.hasScreenshot}<a href={'?page=' + data.evidencePage + '&evidence=' + e.id}>
            View attached image
          </a>{/if}
      </article>{/each}
    {#if item.hasMoreEvidence || data.evidencePage > 1}<nav class="adm-pagination">
        {#if data.evidencePage > 1}<a href={'?page=' + (data.evidencePage - 1)}>
            Previous evidence
          </a>{/if}<span>Page {data.evidencePage}</span>{#if item.hasMoreEvidence}<a
            href={'?page=' + (data.evidencePage + 1)}
          >
            Next evidence
          </a>{/if}
      </nav>{/if}
  </section>
  <Decision kind="report" {item} />
  <section class="adm-card">
    <h2>Case history</h2>
    {#each item.events as e}<p>
        <strong>{label(e.operation)}</strong>
        {e.action ? label(e.action) : ''} · {e.actor} · {formatDate(e.at)}<br />{e.reason ?? ''}
      </p>{:else}<p class="adm-empty">No decisions yet.</p>{/each}
  </section>
</div>
