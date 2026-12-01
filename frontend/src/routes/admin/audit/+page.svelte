<script lang="ts">
  import type { PageData } from './$types';
  import { label, formatDate } from '#lib/admin/client.ts';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>Activity log | PopcatScan</title></svelte:head>
<div class="adm-page-head"><h1>Activity log</h1></div>
<section class="adm-card">
  <div class="adm-table-wrap">
    <table class="adm-table">
      <thead>
        <tr><th>Time</th><th>Actor</th><th>Operation</th><th>Target</th><th>Result</th></tr>
      </thead><tbody>
        {#each data.audit.items as event}<tr>
            <td>{formatDate(event.at)}</td><td>{event.actor}</td><td>
              {label(event.operation)}
            </td><td class="adm-mono">{event.subject || '—'}</td><td>
              <span class="adm-badge">{event.status}</span>
            </td>
          </tr>{/each}
      </tbody>
    </table>
  </div>
  <nav class="adm-pagination">
    {#if data.audit.page > 1}<a href={'?page=' + (data.audit.page - 1)}>Previous</a>{/if}<span>
      Page {data.audit.page}
    </span>{#if data.audit.hasMore}<a href={'?page=' + (data.audit.page + 1)}>Next</a>{/if}
  </nav>
</section>
