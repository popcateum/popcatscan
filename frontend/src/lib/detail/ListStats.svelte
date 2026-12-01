<script lang="ts">
  import { ArrowUpRight } from '@lucide/svelte';
  import { gasPrice as formatGasPrice } from '#lib/format.ts';
  import { units, num } from './format';
  import type { ListSummary } from './listing';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  let {
    summary,
    mode,
    gasPrice,
  }: { summary: ListSummary | null; mode: 'blocks' | 'transactions'; gasPrice: string | null } =
    $props();
  const value = (raw: string | null) => (raw === null ? '—' : units(raw, 18, 8) + ' ' + symbol);
  const cells = $derived(
    summary
      ? mode === 'blocks'
        ? [
            {
              label: 'Network utilization (24h)',
              value: summary.utilization === null ? '—' : summary.utilization + '%',
            },
            {
              label: 'Latest indexed block',
              value: summary.height === null ? '—' : num(summary.height),
              href: summary.height === null ? undefined : '/block/' + summary.height,
            },
            { label: 'Blocks (24h)', value: num(summary.blocks) },
            {
              label: 'Burnt fees (24h)',
              value: value(summary.burntFeesWei),
              title: 'Base fees burned on blocks supporting EIP-1559',
            },
          ]
        : [
            { label: 'Transactions (24h)', value: num(summary.transactions) },
            {
              label: 'Gas price',
              value: gasPrice === null ? '—' : formatGasPrice(gasPrice) + ' Gwei',
            },
            { label: 'Total transaction fee (24h)', value: value(summary.feesWei) },
            { label: 'Avg. transaction fee (24h)', value: value(summary.avgFeeWei) },
          ]
      : [],
  );
</script>

{#if summary?.height != null}
  <div class="stats" aria-label="Network statistics">
    {#each cells as cell}
      <div class="explorer-card stat" title={cell.title || undefined}>
        <div class="label">{cell.label}</div>
        {#if cell.href}<a href={cell.href}>{cell.value}<ArrowUpRight size={14} /></a>{:else}<span>
            {cell.value}
          </span>{/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .stats {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 1rem;
    margin-bottom: 1rem;
  }
  .stat {
    padding: 1rem 1.15rem;
    min-width: 0;
  }
  .label {
    font-size: 0.75rem;
    letter-spacing: 0.035em;
    font-weight: 480;
    color: var(--muted);
    text-transform: uppercase;
    margin-bottom: 0.28rem;
  }
  .stat span,
  .stat a {
    font-size: 1.1rem;
    font-weight: 500;
    overflow-wrap: anywhere;
    letter-spacing: -0.025em;
  }
  .stat a {
    display: flex;
    align-items: center;
    gap: 0.3rem;
  }
  @media (max-width: 850px) {
    .stats {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 0.65rem;
    }
  }
  @media (max-width: 520px) {
    .stat {
      padding: 0.65rem 0.75rem;
    }
    .label {
      font-size: 0.64rem;
    }
    .stat span,
    .stat a {
      font-size: 0.93rem;
    }
  }
</style>
