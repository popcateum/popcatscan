<script lang="ts">
  import { ChevronDown } from '@lucide/svelte';
  import type { Snippet } from 'svelte';
  let { children }: { children: Snippet } = $props();
</script>

<details class="explorer-card extra">
  <summary>
    <span>More Details</span><span class="toggle">
      <ChevronDown size={15} /><span class="closed">Click to show more</span><span class="opened">
        Click to show less
      </span>
    </span>
  </summary>
  {@render children()}
</details>

<style>
  .extra {
    margin-top: 0.3rem;
  }
  summary {
    cursor: pointer;
    list-style: none;
    display: grid;
    grid-template-columns: minmax(12rem, 24%) 1fr;
    align-items: center;
    gap: 0.7rem;
    padding: 1rem 1.25rem;
    font-size: 0.85rem;
    color: var(--muted);
  }
  summary::-webkit-details-marker {
    display: none;
  }
  .toggle {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    color: var(--blue);
  }
  .opened,
  details[open] .closed {
    display: none;
  }
  details[open] .opened {
    display: inline;
  }
  details[open] .toggle :global(svg) {
    transform: rotate(180deg);
  }
  details[open] summary {
    border-bottom: 1px solid var(--line);
  }
  @media (max-width: 700px) {
    summary {
      grid-template-columns: auto 1fr;
    }
  }
</style>
