<script lang="ts">
  let { mode }: { mode?: string } = $props();
</script>

{#if mode === 'demo'}
  <span title="Generated sample blocks and transactions">Demo data</span>
{:else if !mode}
  <span>API offline</span>
{/if}

<style>
  :global(:where([data-design='classic'])) {
    span {
      flex-shrink: 0;
      font-size: 0.68rem;
      line-height: 1.5;
      padding: 1px 5px;
      background: var(--tint);
      border: 1px solid var(--line);
      border-radius: 4px;
      color: var(--muted);
    }
  }
  :global(:where([data-design='popcateum'])) {
    span {
      font: 0.72rem/1.45 var(--mono);
      white-space: nowrap;
      text-transform: none;
      padding: 1px 6px;
      color: var(--navy);
      background: var(--butter);
      border: 1px solid var(--edge-dark);
    }
    @media (max-width: 360px) {
      span {
        font-size: 0.65rem;
        padding-inline: 0.22rem;
      }
    }
  }
</style>
