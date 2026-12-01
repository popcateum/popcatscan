<script lang="ts">
  import { formatDate, label } from './client';
  let {
    items = [],
    status,
    page,
    hasMore,
    kind,
    filters = { kind: '', category: '', address: '' },
  }: {
    filters?: { kind: string; category: string; address: string };
    items: any[];
    status: string;
    page: number;
    hasMore: boolean;
    kind: 'reports' | 'submissions';
  } = $props();
  function pageUrl(n: number) {
    const q = new URLSearchParams({ status, page: String(n) });
    if (kind === 'reports') for (const [k, v] of Object.entries(filters)) if (v) q.set(k, v);
    return '?' + q.toString();
  }
  const reports = $derived(kind === 'reports');
  const statuses = $derived(
    reports
      ? ['all', 'open', 'reviewing', 'proposed', 'needs_info', 'resolved', 'dismissed']
      : ['pending', 'approved', 'rejected', 'all'],
  );
</script>

<div class="adm-page-head"><h1>{reports ? 'Report center' : 'Project submissions'}</h1></div>
<section class="adm-card">
  <form method="GET" class="adm-controls">
    <label for="queue-state">Status</label><select id="queue-state" name="status" value={status}>
      {#each statuses as state}<option value={state}>{label(state)}</option>{/each}
    </select>
    {#if reports}
      <label for="queue-kind">Target</label><select
        name="kind"
        id="queue-kind"
        value={filters.kind}
      >
        <option value="">
          All targets
        </option>{#each ['token', 'collection', 'nft', 'contract'] as type}<option value={type}>
            {label(type)}
          </option>{/each}
      </select>
      <label for="queue-category">Category</label><select
        name="category"
        id="queue-category"
        value={filters.category}
      >
        <option value="">
          All reasons
        </option>{#each ['phishing', 'impersonation', 'misleading', 'abuse', 'copyright', 'privacy', 'suspicious_activity', 'other'] as c}<option
            value={c}
          >
            {label(c)}
          </option>{/each}
      </select>
      <input
        aria-label="Contract address"
        name="address"
        class="adm-input"
        value={filters.address}
        placeholder="Contract address (0x…)"
        style="max-width:220px"
      />
    {/if}
    <button class="adm-button">Filter</button>
  </form>
  {#if items.length}<div class="adm-table-wrap">
      <table class="adm-table">
        <thead>
          <tr>
            <th>{reports ? 'Target' : 'Project'}</th><th>
              {reports ? 'Reason' : 'Submitted by'}
            </th><th>Status</th><th>Received</th><th></th>
          </tr>
        </thead><tbody>
          {#each items as item}<tr>
              <td>
                {#if reports}<strong>{label(item.kind)}</strong><br />{/if}<a
                  class="adm-mono"
                  href={'/admin/' + kind + '/' + item.id}
                >
                  {item.address.slice(0, 8)}…{item.address.slice(-6)}{item.tokenId
                    ? ' #' + item.tokenId
                    : ''}
                </a>
              </td>
              <td>{reports ? label(item.category) : item.wallet.slice(0, 10) + '…'}</td><td>
                <span class="adm-badge">{label(item.status)}</span>{#if item.proposal}
                  <span class="adm-badge">Proposal</span>{/if}
              </td>
              <td>{formatDate(item.createdAt ?? item.submittedAt)}</td><td>
                <a href={'/admin/' + kind + '/' + item.id}>Review</a>
              </td>
            </tr>{/each}
        </tbody>
      </table>
    </div>{:else}<p class="adm-empty">
      No {reports ? 'reports' : 'submissions'} match this status.
    </p>{/if}
  <nav class="adm-pagination" aria-label="Pages">
    {#if page > 1}<a href={pageUrl(page - 1)}>Previous</a>{/if}<span>
      Page {page}
    </span>{#if hasMore}<a href={pageUrl(page + 1)}>Next</a>{/if}
  </nav>
</section>
