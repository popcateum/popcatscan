<script lang="ts">
  import { BadgeCheck } from '@lucide/svelte';
  let {
    label,
    items,
  }: {
    label: string;
    items: { text: string; href: string; active?: boolean; verified?: boolean }[];
  } = $props();
</script>

<nav class="record-nav" aria-label={label} data-sveltekit-reset="false">
  {#each items as item (item.href)}
    <a href={item.href} aria-current={item.active ? 'page' : undefined}>
      {item.text}
      {#if item.verified}<span title="Verified contract source">
          <BadgeCheck size={14} role="img" aria-label="Verified contract source" />
        </span>{/if}
    </a>
  {/each}
</nav>

<style>
  .record-nav {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.4rem;
    margin: 0 0 1rem;
  }
  .record-nav a {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
    padding: 0.35rem 0.68rem;
    background: var(--desktop, var(--tint));
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 0.5rem);
    color: var(--ink);
    font-size: 0.81rem;
    line-height: 1.4;
    font-weight: 550;
  }
  .record-nav a:hover {
    background: var(--accent-tint);
    color: var(--blue);
    text-decoration: none;
  }
  .record-nav a[aria-current='page'] {
    background: #0784c3;
    border-color: #0784c3;
    color: #fff;
  }
  .record-nav span {
    display: inline-flex;
    color: var(--green);
  }
  a[aria-current='page'] span {
    color: inherit;
  }
  :global(:where([data-design='popcateum'])) {
    .record-nav a {
      border: 2px solid;
      border-color: var(--edge);
    }
    .record-nav a[aria-current='page'] {
      background: var(--mint);
      border-color: var(--edge);
      color: var(--navy);
      box-shadow: 2px 2px var(--shade);
    }
  }
</style>
