<script lang="ts">
  import { afterNavigate } from '$app/navigation';
  import { Search, SlidersHorizontal } from '@lucide/svelte';
  import type { Snippet } from 'svelte';
  let {
    label = 'Filters',
    active = false,
    search = false,
    children,
  }: {
    label?: string;
    active?: boolean;
    search?: boolean;
    children: Snippet;
  } = $props();
  let menu: HTMLDetailsElement;
  let trigger: HTMLElement;
  afterNavigate(() => {
    if (menu) menu.open = false;
  });
  function closeOutside(event: PointerEvent) {
    if (menu.open && event.target instanceof Node && !menu.contains(event.target))
      menu.open = false;
  }
  function escape(event: KeyboardEvent) {
    if (menu.open && event.key === 'Escape') {
      menu.open = false;
      trigger.focus();
    }
  }
</script>

<svelte:window onpointerdown={closeOutside} onkeydown={escape} />
<details bind:this={menu}>
  <summary class="bevel" bind:this={trigger} class:active>
    {#if search}<Search size={14} />{:else}<SlidersHorizontal size={14} />{/if}
    {label}{#if active}<span class="dot" aria-label="Filters applied"></span>{/if}
  </summary>
  <div class="filter-panel">{@render children()}</div>
</details>

<style>
  details {
    position: relative;
  }
  summary {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    width: max-content;
    list-style: none;
    cursor: pointer;
    padding: 0.34rem 0.58rem;
    min-height: 1.95rem;
    color: var(--ink);
    font-size: 0.78rem;
  }
  :global(:where([data-design='classic'])) summary {
    border: 1px solid var(--line);
    border-radius: 0.45rem;
    background: var(--panel);
  }
  summary::-webkit-details-marker {
    display: none;
  }
  :global(:where([data-design='popcateum'])) summary,
  details[open] summary,
  summary:hover,
  summary.active {
    background: var(--tint);
  }
  :global([data-design='popcateum']) {
    details[open] summary,
    summary:hover,
    summary.active {
      background: var(--accent-tint);
      border-color: var(--inset-edge);
    }
    .filter-panel {
      border: 2px solid;
      border-color: var(--edge);
    }
  }
  .dot {
    background: var(--blue);
    width: 6px;
    height: 6px;
    border-radius: 50%;
  }
  .filter-panel {
    position: absolute;
    right: 0;
    top: calc(100% + 0.4rem);
    z-index: 5;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 0.65rem);
    box-shadow: var(--popup-shadow, 0 5px 20px #172e5018);
    width: min(22rem, calc(100vw - 4.25rem));
  }
  .filter-panel :global(form) {
    border: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 0.55rem;
    padding: 0.85rem;
    margin: 0;
  }
  .filter-panel :global(label) {
    width: 100%;
    align-self: stretch;
  }
  .filter-panel :global(input),
  .filter-panel :global(select) {
    width: 100%;
  }
  @media (max-width: 700px) {
    .filter-panel {
      left: 0;
      right: auto;
    }
  }
</style>
