<script lang="ts">
  import type { PageData } from './$types';
  import { runAdmin, formatDate, label } from '#lib/admin/client.ts';
  import { invalidateAll } from '$app/navigation';
  let previews = $state<Record<string, Record<string, any>>>({});
  async function preview(id: string) {
    try {
      previews[id] = await runAdmin('get_settings_proposal', { proposal_id: id });
    } catch (e) {
      issue = (e as Error).message;
    }
  }
  let { data }: { data: PageData } = $props();
  let reasons = $state<Record<string, string>>({}),
    issue = $state(''),
    busy = $state(false);
  async function decide(id: string, decision: string) {
    issue = '';
    busy = true;
    try {
      await runAdmin('decide_settings_proposal', {
        proposal_id: id,
        decision,
        reason: reasons[id] ?? '',
      });
      await invalidateAll();
    } catch (e) {
      issue = (e as Error).message;
    } finally {
      busy = false;
    }
  }
</script>

<svelte:head><title>Change proposals | PopcatScan</title></svelte:head>
<div class="adm-page-head"><h1>Change proposals</h1></div>
<div class="adm-controls">
  <a href="/admin/reports?status=proposed">Report proposals →</a><a
    href="/admin/submissions?status=pending"
  >
    Project submissions →
  </a>
</div>
{#if issue}<p class="adm-error" role="alert">{issue}</p>{/if}
<div class="adm-stack" style="margin-top:14px">
  {#each data.proposals.items as p}<section class="adm-card">
      <div class="adm-page-head">
        <h2>{label(p.operation)}</h2>
        <span class="adm-badge">{p.status}</span>
      </div>
      <p class="adm-muted">{p.actor} · {formatDate(p.at)}</p>
      <p>{p.reason}</p>
      <dl class="adm-dl">
        {#each Object.entries(p.arguments) as [k, v]}<dt>{k}</dt>
          <dd>{String(v)}</dd>{/each}{#each p.assets as asset}<dt>Asset change</dt>
          <dd>{asset}</dd>{/each}
      </dl>
      {#if p.assets.length}<button class="adm-button" onclick={() => preview(p.id)}>
          Preview proposed assets
        </button>{/if}
      {#if previews[p.id]}<div class="adm-controls">
          {#each ['siteLogo', 'chainLogo', 'favicon'] as field}{#if previews[p.id][field]}<figure>
                <img class="adm-image" alt={field} src={previews[p.id][field]} />
                <figcaption>{field}</figcaption>
              </figure>{:else if field in previews[p.id]}<p>
                {field} will use its default.
              </p>{/if}{/each}
        </div>{/if}
      {#if p.status === 'pending' && data.staff?.role === 'owner'}<div class="adm-form">
          <label>Decision reason<input required bind:value={reasons[p.id]} /></label>
          <div class="adm-controls">
            <button
              disabled={busy || !reasons[p.id]?.trim()}
              class="adm-primary"
              onclick={() => decide(p.id, 'approve')}
            >
              Approve change
            </button><button
              disabled={busy || !reasons[p.id]?.trim()}
              class="adm-button"
              onclick={() => decide(p.id, 'reject')}
            >
              Reject
            </button>
          </div>
        </div>{/if}
    </section>{:else}<section class="adm-card">
      <p class="adm-empty">No configuration changes have been proposed.</p>
    </section>{/each}
</div>
