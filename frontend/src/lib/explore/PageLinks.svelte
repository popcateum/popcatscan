<script lang="ts">
  import { page as route } from '$app/state';
  import { href } from './data';
  let { page, count }: { page: number; count: number } = $props();
  const last = $derived(Math.max(1, Math.ceil(count / 25)));
  const link = (p: number) =>
    href(route.url.pathname, route.url.searchParams, { page: p === 1 ? null : p });
</script>

{#if last > 1 || page > 1}
  <nav class="x-pager" aria-label="Pages">
    {#if page > 1}<a class="x-link" href={link(page - 1)}>Previous</a>{/if}
    Page {page.toLocaleString('en-US')} of {last.toLocaleString('en-US')}
    {#if page < last}<a class="x-link" href={link(page + 1)}>Next</a>{/if}
  </nav>
{/if}
