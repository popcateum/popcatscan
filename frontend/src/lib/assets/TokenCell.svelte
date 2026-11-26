<script lang="ts">
  import type { TokenMetadata } from './types';
  import { nameOf, tokenUrl } from './format';
  import { short } from '#lib/format.ts';
  import { Coins, Layers3 } from '@lucide/svelte';

  let { item, address }: { item: TokenMetadata; address: string } = $props();
</script>

<div class="asset-cell">
  <span class="asset-icon" aria-hidden="true">
    {#if item.hasLogo}<img src={'/token/' + address + '/logo'} alt="" width="24" height="24" loading="lazy" />
    {:else if item.standard === 'ERC-20'}<Coins size={16} />{:else}<Layers3 size={16} />{/if}
  </span>
  <div>
    <a class="asset-link" href={tokenUrl(address)} title={nameOf(item)}>{nameOf(item)}</a>
    <span class="asset-sub" title={address}>
      {item.symbol && item.symbol !== nameOf(item) ? item.symbol + ' · ' : ''}{short(address, 4)}
    </span>
  </div>
</div>
