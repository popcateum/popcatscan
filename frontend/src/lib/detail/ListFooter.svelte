<script lang="ts">
  import Pager from './Pager.svelte';
  import { rowCounts } from './listing';
  let {
    path,
    page,
    pageSize,
    total,
  }: { path: string; page: number; pageSize: number; total: number } = $props();
  const url = $derived(new URL(path, 'http://localhost'));
  const retained = $derived(
    [...url.searchParams].filter(([key]) => !['page', 'pageSize', 'ps'].includes(key)),
  );
</script>

<div class="explorer-table-footer list-footer">
  <form method="get" action={url.pathname} data-sveltekit-reset="false">
    {#each retained as [name, value]}<input type="hidden" {name} {value} />{/each}
    <label>
      Show rows
      <select
        name="pageSize"
        value={pageSize}
        onchange={(event) => event.currentTarget.form?.requestSubmit()}
      >
        {#each rowCounts as size}<option value={size}>{size}</option>{/each}
      </select>
    </label>
    <noscript><button>Apply</button></noscript>
  </form>
  <Pager {path} {page} {pageSize} {total} />
</div>

<style>
  .list-footer {
    justify-content: space-between;
    flex-wrap: wrap;
  }
  form,
  label {
    display: flex;
    align-items: center;
    gap: 0.45rem;
  }
  label {
    font-size: 0.785rem;
    color: var(--muted);
    white-space: nowrap;
  }
  select {
    background-color: var(--panel);
    color: var(--ink);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 0.42rem);
    font-size: 0.76rem;
    padding: 0.32rem 2rem 0.32rem 0.5rem;
    cursor: pointer;
  }
</style>
