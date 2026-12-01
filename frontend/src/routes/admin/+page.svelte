<script lang="ts">
  import type { PageData } from './$types';
  import { formatDate, label } from '#lib/admin/client.ts';
  let { data }: { data: PageData } = $props();
  const metrics = $derived([
    ['Open reports', data.dashboard.reportStats.opened, '/admin/reports'],
    ['Pending submissions', data.dashboard.queue.submissions, '/admin/submissions'],
    [
      'Pending proposals',
      data.dashboard.settingsProposals +
        data.dashboard.reportStats.proposed +
        data.dashboard.queue.profileProposals,
      '/admin/proposals',
    ],
    ['Block lag', data.network.lag ?? '—', '/admin/settings'],
  ]);
</script>

<svelte:head><title>Admin overview | PopcatScan</title></svelte:head>
<div class="adm-page-head">
  <h1>Overview</h1>
  <span class="adm-badge">{data.chainName}</span>
</div>
<div class="adm-stats">
  {#each metrics as m}<div class="adm-card adm-stat">
      <span>{m[0]}</span><strong>{m[1]}</strong>
      {#if data.staff?.role === 'owner' || (data.staff?.role === 'reviewer' && ['/admin/reports', '/admin/submissions'].includes(String(m[2])))}<a
          href={String(m[2])}
        >
          View →
        </a>{/if}
    </div>{/each}
</div>
<div class="adm-stack">
  <section class="adm-card">
    <h2>Chain status</h2>
    <dl class="adm-dl">
      <dt>RPC head</dt>
      <dd>{data.network.rpcHeight?.toLocaleString('en-US') ?? 'Unavailable'}</dd>
      <dt>Indexed block</dt>
      <dd>{data.network.indexed.height?.toLocaleString('en-US') ?? '—'}</dd>
      <dt>Earliest indexed block</dt>
      <dd>{data.network.indexed.first ?? '—'}</dd>
      <dt>Historical blocks remaining</dt>
      <dd>{data.network.indexed.remaining ?? '—'}</dd>
      <dt>Oldest pending submission</dt>
      <dd>{formatDate(data.dashboard.queue.oldestSubmission)}</dd>
    </dl>
  </section>
  <section class="adm-card">
    <h2>Recent reports</h2>
    {#if data.dashboard.recentReports.length}
      <div class="adm-table-wrap">
        <table class="adm-table">
          <thead>
            <tr><th>Target</th><th>Category</th><th>Status</th><th>Updated</th></tr>
          </thead><tbody>
            {#each data.dashboard.recentReports as r}<tr>
                <td>
                  {#if data.staff?.role !== 'viewer'}<a href={'/admin/reports/' + r.id}>
                      {label(r.kind)}
                    </a>{:else}{label(r.kind)}{/if}
                </td><td>{label(r.category)}</td><td>
                  <span class="adm-badge">{r.status}</span>
                </td><td>{formatDate(r.updatedAt)}</td>
              </tr>{/each}
          </tbody>
        </table>
      </div>
    {:else}<p class="adm-empty">No reports have been filed.</p>{/if}
  </section>
</div>

<section class="adm-card" style="margin-top:16px">
  <h2>Review activity · last 30 days</h2>
  {#if data.dashboard.reviewMetrics?.length}<div class="adm-table-wrap">
      <table class="adm-table">
        <thead>
          <tr>
            <th>Reviewer</th><th>Decisions</th><th>Restorations</th><th>
              Median hours from filing
            </th>
          </tr>
        </thead><tbody>
          {#each data.dashboard.reviewMetrics as row}<tr>
              <td>{row.by}</td><td>{row.decisions}</td><td>{row.restored}</td><td>
                {row.medianHours}
              </td>
            </tr>{/each}
        </tbody>
      </table>
    </div>
  {:else}<p class="adm-empty">No report decisions in this period.</p>{/if}
</section>
