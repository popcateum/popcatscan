<script lang="ts">
  import type { Snippet } from 'svelte';
  import Pager from '#lib/detail/Pager.svelte';
  import '#lib/detail/detail.css';
  import './services.css';
  let {
    title = '',
    columns,
    result,
    path,
    children,
    heading,
    empty = 'No matching records found.',
  }: {
    title?: string;
    columns: string[];
    result: { total: number; page: number; pageSize: number; items: unknown[] };
    path: string;
    children: Snippet;
    heading?: Snippet;
    empty?: string;
  } = $props();
</script>

<section class="more-card services-results">
  {#if heading}{@render heading()}{:else if title}<h2>{title}</h2>{/if}
  <div class="services-toolbar">
    <span>
      {result.total.toLocaleString('en-US')}
      {result.total === 1 ? 'record' : 'records'} found
    </span>
    <Pager page={result.page} pageSize={result.pageSize} total={result.total} {path} />
  </div>
  <div class="services-scroll">
    <table class="more-table">
      <thead>
        <tr>
          {#each columns as c}<th>{c}</th>{/each}
        </tr>
      </thead>
      <tbody>
        {#if result.items.length}{@render children()}{:else}<tr>
            <td class="services-empty" colspan={columns.length}>{empty}</td>
          </tr>{/if}
      </tbody>
    </table>
  </div>
</section>
