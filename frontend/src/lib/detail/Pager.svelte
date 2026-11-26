<script lang="ts">
  import { ChevronLeft, ChevronRight } from '@lucide/svelte';
  import { num } from './format';
  let {
    page,
    pageSize,
    total,
    path,
  }: { page: number; pageSize: number; total: number; path: string } = $props();
  const pageCount = $derived(Math.max(1, Math.ceil(total / pageSize)));
  function url(target: number) {
    const url = new URL(path, 'http://localhost');
    if (pageSize !== 25) url.searchParams.set('pageSize', String(pageSize));
    if (target === 1) url.searchParams.delete('page');
    else url.searchParams.set('page', String(target));
    return url.pathname + url.search + url.hash;
  }
</script>

<nav class="explorer-pager" aria-label="Pagination">
  {#if page > pageCount}
    {#if pageCount > 1}<a aria-label="First page" href={url(1)}>First</a>{/if}
    <span class="explorer-page-current">Page {num(page)} is out of range</span>
    <a aria-label="Last page" href={url(pageCount)}>Go to page {num(pageCount)}</a>
  {:else}
    {#if page > 1}
      <a aria-label="First page" href={url(1)}>First</a>
      <a aria-label="Previous page" href={url(page - 1)}><ChevronLeft size={13} /></a>
    {:else}
      <span aria-disabled="true">First</span><span aria-disabled="true" aria-label="Previous page">
        <ChevronLeft size={13} />
      </span>
    {/if}
    <span class="explorer-page-current">Page {num(page)} of {num(pageCount)}</span>
    {#if page < pageCount}
      <a aria-label="Next page" href={url(page + 1)}><ChevronRight size={13} /></a>
      <a aria-label="Last page" href={url(pageCount)}>Last</a>
    {:else}
      <span aria-disabled="true" aria-label="Next page">›</span><span aria-disabled="true">
        Last
      </span>
    {/if}
  {/if}
</nav>
