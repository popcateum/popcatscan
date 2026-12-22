<script lang="ts">
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import { convertUnit } from '#lib/more/devtools/units.ts';
  import '#lib/more/devtools/devtools.css';
  const units = $derived([
    'Wei',
    'KWei',
    'MWei',
    'GWei',
    'Szabo',
    'Finney',
    symbol,
    'K' + symbol,
    'M' + symbol,
    'G' + symbol,
    'T' + symbol,
  ]);
  let current = $state(0),
    value = $state('1000000000000000000');
  const values = $derived.by(() => {
    try {
      return units.map((_, i) => convertUnit(value, current * 3, i * 3));
    } catch {
      return null;
    }
  });
</script>

<ToolFrame
  title="Unit Converter"
  description={'Convert ' + symbol + ' between wei, gwei and other denominations.'}
>
  <section class="more-card dev-panel">
    <h2>Enter any value</h2>
    <div class="units">
      {#each units as label, i}
        <label>
          <input
            aria-label={label}
            inputmode="decimal"
            maxlength="256"
            value={current === i ? value : (values?.[i] ?? '')}
            oninput={(e) => {
              current = i;
              value = e.currentTarget.value;
            }}
          /><span>
            {label}
            {#if i === 6}(1){:else}(10<sup>{i * 3 - 18}</sup>){/if}
          </span>
        </label>
      {/each}
    </div>
    {#if !values}<p class="more-error" role="alert">Enter a nonnegative decimal number.</p>{/if}
  </section>
</ToolFrame>

<style>
  .units {
    display: grid;
    gap: 0.65rem;
  }
  .units label {
    display: flex;
    align-items: stretch;
    gap: 0;
  }
  .units input {
    border-radius: var(--control-radius, 0.45rem 0 0 0.45rem);
  }
  .units span {
    display: flex;
    align-items: baseline;
    justify-content: center;
    min-width: 7.8rem;
    padding: 0.6rem;
    border: 1px solid var(--line);
    border-left: 0;
    background: var(--tint);
    border-radius: var(--control-radius, 0 0.45rem 0.45rem 0);
    color: var(--muted);
  }
  sup {
    line-height: 1;
  }
  :global(:where([data-design='popcateum'])) {
    .units span {
      min-width: 8.7rem;
      white-space: nowrap;
    }
    @media (max-width: 490px) {
      .units span {
        min-width: 7rem;
        font-size: 0.73rem;
        padding-inline: 0.25rem;
      }
    }
  }
</style>
