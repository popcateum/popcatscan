<script lang="ts">
  import type { Implementation } from '#lib/blockchain/views.ts';
  let { implementation }: { implementation: Implementation } = $props();
</script>

<aside class="explorer-card">
  <strong>Proxy implementation</strong>
  <a class="explorer-code" href={'/address/' + implementation.address + '?tab=contract'}>
    {implementation.address}
  </a>
  <span>{implementation.verified ? 'Verified runtime' : 'Source unverified'}</span>
  <small>
    ERC-1967 · <a href={'/block/' + implementation.blockHash}>
      Block {implementation.blockNumber.toLocaleString('en-US')}
    </a>
  </small>
</aside>

<style>
  aside {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.65rem;
    padding: 1rem;
    margin-bottom: 0.8rem;
    font-size: 0.85rem;
    overflow-wrap: anywhere;
  }
  small,
  span {
    color: var(--muted);
  }
</style>
