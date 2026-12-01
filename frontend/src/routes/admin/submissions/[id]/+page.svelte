<script lang="ts">
  import type { PageData } from './$types';
  import Decision from '#lib/admin/Decision.svelte';
  import { formatDate } from '#lib/admin/client.ts';
  let { data }: { data: PageData } = $props();
  const item = $derived(data.item);
</script>

<svelte:head><title>Review submission | PopcatScan</title></svelte:head>
<a href="/admin/submissions">← Project submissions</a>
<div class="adm-page-head">
  <h1>Review submission</h1>
  <span class="adm-badge">{item.status}</span>
</div>
<div class="adm-stack">
  <section class="adm-card">
    <dl class="adm-dl">
      <dt>Contract</dt>
      <dd><a class="adm-mono" href={'/token/' + item.address}>{item.address}</a></dd>
      <dt>Applicant wallet</dt>
      <dd class="adm-mono">{item.wallet}</dd>
      <dt>Authority</dt>
      <dd>{item.authority}</dd>
      <dt>Proof block</dt>
      <dd class="adm-mono">{item.proofBlockHash}</dd>
      <dt>Submitted</dt>
      <dd>{formatDate(item.submittedAt)}</dd>
    </dl>
  </section>
  <div class="adm-pair">
    {#each [{ title: 'Published profile', profile: item.current, image: item.currentImage }, { title: 'Submitted profile', profile: item, image: item.image }] as col}<section
        class="adm-card"
      >
        <h2>{col.title}</h2>
        {#if col.image}<img class="adm-image" src={col.image} alt={col.title + ' logo'} />{:else}<p
            class="adm-empty"
          >
            {col.title === 'Submitted profile' ? 'No new logo submitted.' : 'No published logo.'}
          </p>{/if}
        <p>{col.profile?.description ?? '—'}</p>
        <p class="adm-mono">{col.profile?.website ?? '—'}</p>
      </section>{/each}
  </div>
  <Decision kind="submission" {item} />
</div>
