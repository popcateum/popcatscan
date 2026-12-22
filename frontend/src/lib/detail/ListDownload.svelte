<script lang="ts">
  import { Download } from '@lucide/svelte';
  let { items, filename }: { items: object[]; filename: string } = $props();

  function cell(value: unknown) {
    const raw = value == null ? '' : String(value);
    const safe = /^[\s]*[=+@-]/.test(raw) ? "'" + raw : raw;
    return '"' + safe.replaceAll('"', '""') + '"';
  }
  function save() {
    if (!items.length) return;
    const columns = [...new Set(items.flatMap((row) => Object.keys(row)))];
    const csv = [
      columns.map(cell),
      ...items.map((row) => columns.map((key) => cell((row as Record<string, unknown>)[key]))),
    ];
    const url = URL.createObjectURL(
      new Blob(['\uFEFF' + csv.map((row) => row.join(',')).join('\r\n')], {
        type: 'text/csv;charset=utf-8',
      }),
    );
    const anchor = document.createElement('a');
    anchor.href = url;
    anchor.download = filename + '.csv';
    anchor.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
</script>

{#if items.length}
  <button
    type="button"
    class="download bevel"
    title="Download this page as CSV"
    aria-label="Download page data as CSV"
    onclick={save}
  >
    <Download size={14} aria-hidden="true" /><span>Download Page Data</span>
  </button>
{/if}

<style>
  .download {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.35rem;
    padding: 0.32rem 0.52rem;
    font-size: 0.755rem;
    min-width: 1.95rem;
    min-height: 1.95rem;
  }
  :global(:where([data-design='classic'])) .download {
    background: var(--panel);
    border: 1px solid var(--line);
    color: var(--ink);
    border-radius: 0.45rem;
  }
  :global(:where([data-design='popcateum'])) .download,
  .download:hover {
    background: var(--tint);
  }
  @media (max-width: 850px) {
    .download span {
      display: none;
    }
  }
</style>
