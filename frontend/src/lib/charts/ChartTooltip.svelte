<script lang="ts">
  import { onMount } from 'svelte';
  import type { ChartAnchor } from './inspection.svelte.ts';
  let {
    at,
    heading,
    lines,
    ondismiss,
  }: {
    at: ChartAnchor;
    heading: string;
    lines: string[];
    ondismiss: () => void;
  } = $props();
  let tip: HTMLDivElement;
  let width = $state(0),
    height = $state(0);
  let anchor = $state({ x: 0, y: 0 });
  let viewport = $state({ width: 0, height: 0 });
  const x = $derived(Math.max(6, Math.min(anchor.x + 12, viewport.width - width - 6)));
  const y = $derived(
    Math.max(
      6,
      Math.min(
        anchor.y > height + 14 ? anchor.y - height - 10 : anchor.y + 14,
        viewport.height - height - 6,
      ),
    ),
  );

  function position() {
    const rect = at.element.getBoundingClientRect();
    const x = rect.left + at.x,
      y = rect.top + at.y;
    const bounds = { width: document.documentElement.clientWidth, height: window.innerHeight };
    viewport = bounds;
    if (rect.right < 0 || rect.left > bounds.width || rect.bottom < 0 || rect.top > bounds.height)
      ondismiss();
    else anchor = { x, y: Math.max(0, Math.min(bounds.height, y)) };
  }
  $effect(() => {
    position();
  });

  onMount(() => {
    tip.showPopover();
    const listeners = new AbortController();
    const options = { signal: listeners.signal, capture: true };
    window.addEventListener('scroll', position, options);
    window.addEventListener('resize', ondismiss, options);
    window.addEventListener(
      'keydown',
      (e) => {
        if (e.key === 'Escape') ondismiss();
      },
      options,
    );
    window.addEventListener(
      'pointerdown',
      (e) => {
        if (e.target instanceof Node && !at.element.contains(e.target)) ondismiss();
      },
      options,
    );
    return () => listeners.abort();
  });
</script>

<div
  bind:this={tip}
  role="tooltip"
  popover="manual"
  bind:offsetWidth={width}
  bind:offsetHeight={height}
  style:left={x + 'px'}
  style:top={y + 'px'}
>
  <strong>{heading}</strong>
  {#each lines as line}<span>{line}</span>{/each}
</div>

<style>
  div {
    position: fixed;
    inset: auto;
    pointer-events: none;
    margin: 0;
    padding: 0.5rem 0.7rem;
    width: max-content;
    max-width: min(22rem, calc(100vw - 12px));
    overflow-wrap: anywhere;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 6px);
    background: var(--panel);
    color: var(--ink);
    box-shadow: var(--popup-shadow, 0 3px 14px #172a3a26);
    font-size: 0.78rem;
    line-height: 1.5;
    text-align: left;
    font-variant-numeric: tabular-nums;
  }
  strong,
  span {
    display: block;
  }
  span {
    color: var(--muted);
  }
</style>
