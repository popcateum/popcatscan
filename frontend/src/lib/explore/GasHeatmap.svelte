<script lang="ts">
  import type { GasData } from './data';
  import { gwei, utc } from './data';
  import { ChartInspection } from '#lib/charts/inspection.svelte.ts';
  import ChartTooltip from '#lib/charts/ChartTooltip.svelte';
  let { cells, end }: { cells: GasData['heat']; end: number } = $props();
  const grid = $derived(new Map(cells.map((c) => [c.time, c])));
  const first = $derived(Math.floor(end / 86400) * 86400 - 6 * 86400);
  const max = $derived(Math.max(1, ...cells.map((c) => Number(c.wei))));
  const inspect = new ChartInspection<number>();
  const val = $derived(inspect.active ? grid.get(inspect.active.value) : null);
</script>

<div class="heat" aria-label="Average gas price by hour">
  {#each Array(7) as _, day}
    <small>
      {new Intl.DateTimeFormat('en', { weekday: 'short', timeZone: 'UTC' }).format(
        (first + day * 86400) * 1000,
      )}
    </small>
    {#each Array(24) as _, hour}
      {@const time = first + (day * 24 + hour) * 3600}
      {@const c = grid.get(time)}
      <button
        use:inspect.mark={time}
        style:background={c
          ? 'color-mix(in srgb, var(--chart-color, #0784c3) ' +
            Math.max(18, Math.round((Number(c.wei) / max) * 100)) +
            '%, var(--tint))'
          : undefined}
        aria-label={utc(time) + (c ? ' · ' + gwei(c.wei) + ' Gwei' : ' · No indexed prices')}
      ></button>
    {/each}
  {/each}
  <small></small>{#each Array(24) as _, i}<small class="hour">
      {i % 4 === 0 ? i.toString().padStart(2, '0') : ''}
    </small>{/each}
</div>
<div class="scale">UTC hour <span></span> Average Gwei</div>
{#if inspect.active}<ChartTooltip
    at={inspect.active}
    heading={utc(inspect.active.value)}
    lines={val ? [gwei(val.wei) + ' Gwei', val.count + ' transactions'] : ['No indexed prices']}
    ondismiss={inspect.clear}
  />{/if}

<style>
  .heat {
    display: grid;
    grid-template-columns: 27px repeat(24, minmax(0, 1fr));
    gap: 2px;
    align-items: center;
    padding-block: 6px;
  }
  .heat small,
  .scale {
    font-size: 0.66rem;
    color: var(--muted);
  }
  .heat button {
    border: 0;
    min-width: 0;
    height: 16px;
    border-radius: var(--control-radius, 2px);
    background: var(--tint);
    padding: 0;
    outline-offset: 0;
  }
  .heat button:focus,
  .heat button:hover {
    outline: 1px solid var(--chart-color, var(--primary));
  }
  .hour {
    text-align: center;
  }
  .scale {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    margin: 6px 0;
  }
  .scale span {
    width: 90px;
    height: 7px;
    background: linear-gradient(to right, var(--tint), var(--chart-color, #0784c3));
    border-radius: var(--control-radius, 3px);
  }
</style>
