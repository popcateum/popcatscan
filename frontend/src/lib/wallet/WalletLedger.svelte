<script lang="ts">
  import type { Snippet } from 'svelte';
  import Pager from '#lib/detail/Pager.svelte';
  import Empty from '#lib/detail/Empty.svelte';
  import { num } from '#lib/detail/format.ts';

  let {
    page,
    label,
    empty,
    path,
    head,
    rows,
  }: {
    page: { page: number; pageSize: number; total: number; items: unknown[] };
    label: string;
    empty: string;
    path: string;
    head: Snippet;
    rows: Snippet;
  } = $props();
</script>

<div class="explorer-toolbar">
  <span><strong>{num(page.total)}</strong> {label}</span>
  {#if page.total > page.pageSize || page.page > 1}<Pager
      page={page.page}
      pageSize={page.pageSize}
      total={page.total}
      {path}
    />{/if}
</div>
{#if page.items.length}
  <div class="explorer-table-scroll">
    <table><thead><tr>{@render head()}</tr></thead><tbody>{@render rows()}</tbody></table>
  </div>
  {#if page.total > page.pageSize}
    <div class="explorer-table-footer">
      <Pager page={page.page} pageSize={page.pageSize} total={page.total} {path} />
    </div>
  {/if}
{:else}
  <Empty title={page.page > 1 ? 'No entries on this page' : empty} />
{/if}
