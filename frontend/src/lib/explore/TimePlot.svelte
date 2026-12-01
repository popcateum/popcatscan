<script lang="ts">
  import { ChartInspection } from '#lib/charts/inspection.svelte.ts';
  import ChartTooltip from '#lib/charts/ChartTooltip.svelte';
  import { utc } from './data';
  let {
    rows,
    series,
    unit,
    step = 300,
  }: {
    rows: { time: number; values: number[] }[];
    series: { name: string; color: string }[];
    unit: string;
    step?: number;
  } = $props();
  let hidden = $state<string[]>([]);
  const enabled = $derived(
    series.map((s, i) => (!hidden.includes(s.name) ? i : -1)).filter((i) => i >= 0),
  );
  const top = $derived(
    Math.max(0.000000001, ...rows.flatMap((r) => enabled.map((i) => r.values[i]))) * 1.12,
  );
  const fmt = (n: number) =>
    Number(n.toPrecision(5)).toLocaleString('en-US', { maximumFractionDigits: 9 });
  const inspect = new ChartInspection<number>();
  let plot = $state<HTMLDivElement>();
  let bounds = $state<DOMRectReadOnly>();
  const width = $derived(bounds?.width || 600);
  const height = 190;
  const floor = height - 32;
  const right = 10;
  const ticks = $derived(
    [0, 1, 2, 3].map((tick) => {
      const value = (top * tick) / 3;
      return { value, label: fmt(value) };
    }),
  );
  const left = $derived(Math.max(58, ...ticks.map((tick) => tick.label.length * 6 + 8)));
  const x = (t: number) =>
    rows.length === 1
      ? (width + left - right) / 2
      : left + ((t - rows[0].time) / (rows.at(-1)!.time - rows[0].time)) * (width - left - right);
  const y = (v: number) => floor - (v / top) * (floor - 10);
  const path = (s: number) =>
    rows
      .map(
        (r, i) =>
          (i && r.time - rows[i - 1].time <= step * 1.5 ? 'L' : 'M') +
          x(r.time) +
          ' ' +
          y(r.values[s]),
      )
      .join(' ');
  function pick(i: number) {
    if (!plot || !rows.length) return;
    const rect = plot.getBoundingClientRect();
    inspect.show(
      i,
      plot,
      rect.left + (x(rows[i].time) / width) * rect.width,
      rect.top + rect.height / 2,
    );
  }
  function move(e: PointerEvent) {
    if (!plot || !rows.length) return;
    const r = plot.getBoundingClientRect(),
      p = ((e.clientX - r.left) / r.width) * width;
    let best = 0;
    for (let i = 1; i < rows.length; i++)
      if (Math.abs(x(rows[i].time) - p) < Math.abs(x(rows[best].time) - p)) best = i;
    pick(best);
  }
  function key(e: KeyboardEvent) {
    const active = inspect.active?.value ?? 0;
    const next = {
      ArrowLeft: Math.max(0, active - 1),
      ArrowRight: Math.min(rows.length - 1, active + 1),
      Home: 0,
      End: rows.length - 1,
    }[e.key];
    if (next != null) {
      e.preventDefault();
      pick(next);
    }
    if (e.key === 'Escape') inspect.clear();
  }
  const active = $derived(inspect.active && rows[inspect.active.value]);
</script>

{#if rows.length}
  <div
    class="plot"
    role="slider"
    tabindex="0"
    aria-label={unit + ' over time'}
    aria-valuemin="0"
    aria-valuemax={rows.length - 1}
    aria-valuenow={Math.min(rows.length - 1, inspect.active?.value ?? 0)}
    aria-valuetext={active ? utc(active.time) : undefined}
    bind:this={plot}
    bind:contentRect={bounds}
    onpointermove={move}
    onpointerdown={move}
    onpointerleave={inspect.clear}
    onfocus={() => pick(0)}
    onblur={inspect.clear}
    onkeydown={key}
  >
    <svg {height} viewBox={'0 0 ' + width + ' ' + height} aria-hidden="true">
      {#each ticks as tick}<line
          x1={left}
          x2={width - right}
          y1={y(tick.value)}
          y2={y(tick.value)}
          class="grid"
        /><text x={left - 6} y={y(tick.value) + 3} text-anchor="end">{tick.label}</text>{/each}
      {#each enabled as i}
        <path d={path(i)} fill="none" stroke={series[i].color} stroke-width="2.3" />
        {#each rows as r, k}{#if rows.length < 4 || k === 0 || k === rows.length - 1 || r.time - rows[k - 1].time > step * 1.5}<circle
              cx={x(r.time)}
              cy={y(r.values[i])}
              r="2.8"
              fill={series[i].color}
            />{/if}{/each}
      {/each}
      {#if active}<line
          x1={x(active.time)}
          x2={x(active.time)}
          y1="10"
          y2={floor}
          stroke="var(--muted)"
          stroke-dasharray="2 3"
        />{/if}
      <text x={left} y={height - 12}>{utc(rows[0].time).slice(5, 16)}</text>{#if rows.length > 1}<text
          x={width - right}
          y={height - 12}
          text-anchor="end"
        >
          {utc(rows.at(-1)!.time).slice(5, 16)}
        </text>{/if}
    </svg>
  </div>
  <div class="legend">
    {#each series as s}<button
        aria-pressed={!hidden.includes(s.name)}
        onclick={() => {
          hidden = hidden.includes(s.name)
            ? hidden.filter((n) => n !== s.name)
            : hidden.length === series.length - 1
              ? hidden
              : [...hidden, s.name];
        }}
      >
        <i style:background={s.color}></i>{s.name}
      </button>{/each}
  </div>
  {#if active && inspect.active}<ChartTooltip
      at={inspect.active}
      heading={utc(active.time)}
      lines={enabled.map((i) => series[i].name + ' · ' + fmt(active.values[i]) + ' ' + unit)}
      ondismiss={inspect.clear}
    />{/if}
{:else}<p class="x-state">No observations in this period.</p>{/if}

<style>
  .plot {
    touch-action: pan-y;
  }
  .plot svg {
    width: 100%;
    display: block;
  }
  .grid {
    stroke: var(--line);
    stroke-width: 1;
  }
  .plot text {
    font-size: 10px;
    fill: var(--muted);
  }
  .legend {
    display: flex;
    justify-content: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .legend button {
    background: none;
    border: none;
    color: var(--ink);
    font-size: 0.77rem;
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 3px;
  }
  .legend button[aria-pressed='false'] {
    opacity: 0.5;
  }
  .legend i {
    width: 9px;
    height: 9px;
    border-radius: 50%;
  }
</style>
