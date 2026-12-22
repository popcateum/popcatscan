<script lang="ts">
  import { popcateum } from './design.ts';
  import { ChartInspection } from './charts/inspection.svelte.ts';
  import ChartTooltip from './charts/ChartTooltip.svelte';
  let {
    history,
    large = false,
    label = 'Transactions',
    onzoom,
  }: {
    history: { date: string; transactions: number | string }[];
    large?: boolean;
    label?: string;
    onzoom?: (from: string, to: string) => void;
  } = $props();
  let bounds = $state<DOMRectReadOnly>();
  const width = $derived(bounds?.width || (large ? 900 : 360));
  const height = $derived(large ? 230 : 88);
  const top = $derived(large ? 9 : 6);
  const base = $derived(height - 7);
  const max = $derived(Math.max(2, ...history.map((p) => Number(p.transactions))));
  const step = $derived(10 ** Math.floor(Math.log10(max / 2)));
  const ceil = $derived(Math.ceil(max / (step * 2)) * step * 2);
  const fmt = new Intl.NumberFormat('en-US', { notation: 'compact', maximumFractionDigits: 1 });
  const ticks = $derived(
    [0, 0.5, 1].map((portion) => ({
      y: base - portion * (base - top),
      label: fmt.format(ceil * portion),
    })),
  );
  const left = $derived(
    Math.max(large ? 48 : 33, ...ticks.map((tick) => tick.label.length * (large ? 8 : 7) + 8)),
  );
  const pt = $derived(
    history.map((day, i) => ({
      x: left + (history.length === 1 ? 0.5 : i / (history.length - 1)) * (width - left - 4),
      y: base - (Number(day.transactions) / ceil) * (base - top),
    })),
  );
  const path = $derived(
    pt
      .map((p, i) => {
        if (i === 0) return 'M' + p.x + ' ' + p.y;
        const prev = pt[i - 1],
          mid = (prev.x + p.x) / 2;
        return 'C' + mid + ' ' + prev.y + ' ' + mid + ' ' + p.y + ' ' + p.x + ' ' + p.y;
      })
      .join(' '),
  );
  const date = (day: string) =>
    new Intl.DateTimeFormat('en-US', { month: 'short', day: 'numeric', timeZone: 'UTC' }).format(
      new Date(day + 'T00:00:00Z'),
    );
  const inspection = new ChartInspection<number>();
  let plot = $state<HTMLDivElement>(null!);
  let drag = $state<{ id: number; start: number; end: number; x: number } | null>(null);
  const index = $derived(inspection.active?.value ?? 0);
  const day = $derived(history[index]);
  const fullDate = new Intl.DateTimeFormat('en-US', { dateStyle: 'medium', timeZone: 'UTC' });
  const value = $derived(day ? BigInt(day.transactions).toLocaleString('en-US') : '');

  function pointAt(event: PointerEvent) {
    const rect = plot.getBoundingClientRect();
    const x = ((event.clientX - rect.left) / rect.width) * width;
    const fraction = Math.max(0, Math.min(1, (x - left) / (width - left - 4)));
    return Math.round(fraction * (history.length - 1));
  }
  function inspect(i: number) {
    const rect = plot.getBoundingClientRect();
    inspection.show(
      i,
      plot,
      rect.left + (pt[i].x / width) * rect.width,
      rect.top + (pt[i].y / height) * rect.height,
    );
  }
  function move(event: PointerEvent) {
    if (!event.isPrimary) return;
    const i = pointAt(event);
    if (drag && drag.id === event.pointerId) drag.end = i;
    inspect(i);
  }
  function down(event: PointerEvent) {
    if (!event.isPrimary || event.button !== 0) return;
    plot.focus({ preventScroll: true });
    const i = pointAt(event);
    inspect(i);
    if (onzoom && history.length > 1) {
      drag = { id: event.pointerId, start: i, end: i, x: event.clientX };
      plot.setPointerCapture(event.pointerId);
    }
  }
  function up(event: PointerEvent) {
    if (!drag || event.pointerId !== drag.id) return;
    const { start, x } = drag;
    const end = pointAt(event);
    drag = null;
    if (end !== start && Math.abs(event.clientX - x) >= 6) {
      inspection.clear();
      onzoom?.(history[Math.min(start, end)].date, history[Math.max(start, end)].date);
    }
  }
  function keys(event: KeyboardEvent) {
    const last = history.length - 1;
    const next = {
      ArrowRight: Math.min(last, index + 1),
      ArrowLeft: Math.max(0, index - 1),
      Home: 0,
      End: last,
    }[event.key];
    if (next !== undefined) {
      event.preventDefault();
      inspect(next);
    }
    if (event.key === 'Escape') {
      drag = null;
      inspection.clear();
    }
  }
  const gradient = $props.id();
</script>

{#if history.length}
  <div class:large class="graphic">
    <div
      class="plot-area"
      bind:this={plot}
      bind:contentRect={bounds}
      role="slider"
      tabindex="0"
      aria-label={label + ' by UTC day'}
      aria-valuemin={0}
      aria-valuemax={history.length - 1}
      aria-valuenow={Math.min(index, history.length - 1)}
      aria-valuetext={day ? day.date + ' UTC, ' + value + ' ' + label : undefined}
      onpointerdown={down}
      onpointermove={move}
      onpointerup={up}
      onpointercancel={() => {
        drag = null;
        inspection.clear();
      }}
      onlostpointercapture={() => (drag = null)}
      onpointerleave={(e) => {
        if (!drag && e.pointerType !== 'touch') inspection.clear();
      }}
      onfocus={() => inspect(Math.min(index, history.length - 1))}
      onblur={() => {
        drag = null;
        inspection.clear();
      }}
      onkeydown={keys}
    >
      <svg {height} viewBox={'0 0 ' + width + ' ' + height} aria-hidden="true">
        <defs>
          <linearGradient id={gradient} x1="0" y1="0" x2="0" y2="1">
            <stop stop-color="var(--chart-color, #4b9bde)" stop-opacity={popcateum ? 0.16 : 0.22} /><stop
              offset="1"
              stop-color="var(--chart-color, #4b9bde)"
              stop-opacity=".015"
            />
          </linearGradient>
        </defs>
        {#each ticks as tick}
          <line
            x1={left}
            x2={width - 3}
            y1={tick.y}
            y2={tick.y}
            stroke="var(--line)"
            stroke-dasharray="3 4"
          />
          <text
            x={left - 8}
            y={tick.y + 3}
            text-anchor="end"
            fill="var(--muted)"
            font-size={large ? 12 : 10}
          >
            {tick.label}
          </text>
        {/each}
        {#if pt.length > 1}<path
            d={path + 'L' + pt[pt.length - 1].x + ' ' + base + 'H' + left + 'Z'}
            fill={'url(#' + gradient + ')'}
          />
          <path
            d={path}
            fill="none"
            stroke="var(--chart-color, #338cd2)"
            stroke-width={large ? 2.8 : 1.9}
            stroke-linejoin="round"
            vector-effect="non-scaling-stroke"
          />{/if}
        {#if history.length === 1}<circle cx={pt[0].x} cy={pt[0].y} r="3" fill="var(--blue)" />{/if}
        {#if drag && drag.start !== drag.end}
          <rect
            x={Math.min(pt[drag.start].x, pt[drag.end].x)}
            y={top}
            width={Math.abs(pt[drag.start].x - pt[drag.end].x)}
            height={base - top}
            fill="var(--blue)"
            opacity="0.16"
          />
        {:else if inspection.active && pt[index]}
          <line
            x1={pt[index].x}
            x2={pt[index].x}
            y1={top}
            y2={base}
            stroke="var(--muted)"
            stroke-dasharray="3 3"
          />
          <circle
            cx={pt[index].x}
            cy={pt[index].y}
            r="4"
            fill="var(--blue)"
            stroke="var(--panel)"
            stroke-width="1.5"
          />
        {/if}
      </svg>
    </div>
    {#if inspection.active && day && (!drag || drag.start === drag.end)}
      <ChartTooltip
        at={inspection.active}
        heading={fullDate.format(new Date(day.date + 'T00:00:00Z')) + ' UTC'}
        lines={[label + ' · ' + value]}
        ondismiss={inspection.clear}
      />
    {/if}
    <div class="dates" style:padding-left={left + 'px'}>
      <span>{date(history[0].date)}</span>{#if history.length > 2}<span>
          {date(history[Math.floor(history.length / 2)].date)}
        </span>{/if}{#if history.length > 1}<span>
          {date(history[history.length - 1].date)}
        </span>{/if}
    </div>
  </div>
{:else}
  <p class="muted">No indexed history yet.</p>
{/if}

<style>
  .plot-area {
    touch-action: pan-y pinch-zoom;
    user-select: none;
    cursor: crosshair;
  }
  .plot-area:focus-visible {
    outline: 2px solid var(--blue);
    outline-offset: 2px;
  }
  .graphic svg {
    width: 100%;
    display: block;
  }
  .dates {
    display: flex;
    align-items: center;
    justify-content: space-between;
    color: var(--muted);
    font-size: 0.65rem;
    line-height: 1.2;
    margin-top: 3px;
  }
  .large .dates {
    font-size: 0.8rem;
  }
</style>
