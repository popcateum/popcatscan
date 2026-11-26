<script lang="ts">
  import { page } from '$app/state';
  import { count } from '#lib/format.ts';
  let { showExample = false }: { showExample?: boolean } = $props();
  const o = $derived(page.data.overview);
</script>

{#if o?.dataMode === 'live' && o.latestBlock != null && o.totalBlocks > 0}
  <div class="coverage">
    <span>
      Indexed range <a href={'/block/' + (o.latestBlock - o.totalBlocks + 1)}>
        #{count(o.latestBlock - o.totalBlocks + 1)}
      </a>
      – <a href={'/block/' + o.latestBlock}>#{count(o.latestBlock)}</a>
    </span>
    <span>Event coverage {count(o.assetIndexedBlocks)} / {count(o.totalBlocks)} blocks</span>
    {#if showExample && o.chainId === 1213}<a
        href="/token/0x67b21ae3c8d1d1b86c0290b49d854262ac1d9eeb"
      >
        Look up POPEYE on Popcateum
      </a>{/if}
  </div>
{/if}

<style>
  .coverage {
    display: flex;
    align-items: center;
    gap: 7px 20px;
    border-top: 1px solid var(--line);
    flex-wrap: wrap;
    padding: 11px 20px;
    color: var(--muted);
    font-size: 0.77rem;
  }
</style>
