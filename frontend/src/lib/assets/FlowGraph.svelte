<script lang="ts">
  import type { Asset, FlowEdge } from './types';
  import { assetAmount, walletLabel } from './format';
  import ChartTooltip from '#lib/charts/ChartTooltip.svelte';
  import { ChartInspection } from '#lib/charts/inspection.svelte.ts';
  import { Minus, Plus, RotateCcw } from '@lucide/svelte';
  import { count } from '#lib/format.ts';

  let { asset, edges }: { asset: Asset; edges: FlowEdge[] } = $props();
  const senders = $derived([...new Set(edges.map((edge) => edge.from))]);
  const recipients = $derived([...new Set(edges.map((edge) => edge.to))]);
  const accounts = $derived([...new Set([...senders, ...recipients])]);
  let chosen = $state('');
  const selected = $derived(accounts.includes(chosen) ? chosen : '');
  const outbound = $derived(edges.filter((edge) => edge.from === selected));
  const inbound = $derived(edges.filter((edge) => edge.to === selected));
  const amount = (rows: FlowEdge[]) =>
    assetAmount(
      rows.reduce((sum, e) => sum + BigInt(e.amount), 0n).toString(),
      asset.decimals,
      asset.symbol,
    );
  const height = $derived(Math.max(120, Math.max(senders.length, recipients.length) * 43 + 40));
  const highest = $derived(Math.max(1, ...edges.map((edge) => edge.transferCount)));
  const colors = ['#287ac0', '#8b67b0', '#1b9687', '#d58637', '#6678c9', '#c45d83'];
  const inspection = new ChartInspection<FlowEdge>();
  let hoveredAccount = $state('');
  const highlight = $derived(hoveredAccount || selected);
  const activeEdge = $derived(inspection.active?.value);
  let zoom = $state(1);
  let viewport: HTMLDivElement;
  let pan: { id: number; x: number; y: number; left: number; top: number } | null = null;

  function startPan(event: PointerEvent) {
    if (
      event.pointerType !== 'mouse' ||
      event.button !== 0 ||
      !(event.target instanceof Element) ||
      event.target.closest('a, [role="button"]')
    )
      return;
    pan = {
      id: event.pointerId,
      x: event.clientX,
      y: event.clientY,
      left: viewport.scrollLeft,
      top: viewport.scrollTop,
    };
    viewport.setPointerCapture(event.pointerId);
    event.preventDefault();
  }
  function panTo(event: PointerEvent) {
    if (pan?.id !== event.pointerId) return;
    viewport.scrollTo(pan.left - event.clientX + pan.x, pan.top - event.clientY + pan.y);
  }
  const marker = $props.id();
  function y(index: number, size: number) {
    return 16 + ((index + 0.5) / size) * (height - 32);
  }
</script>

<div class="flow-workspace">
  <aside class="accounts" aria-label="Accounts in flow">
    <h3>Account List <small>({accounts.length})</small></h3>
    <div class="parties">
      {#each accounts as address}
        <button
          type="button"
          aria-pressed={address === selected}
          title={address}
          onclick={() => (chosen = selected === address ? '' : address)}
        >
          {walletLabel(address)}
        </button>
      {/each}
    </div>
  </aside>
  <div class="canvas">
    <div class="zoom" role="group" aria-label="Flow diagram zoom">
      <button
        type="button"
        aria-label="Zoom out"
        disabled={zoom <= 0.75}
        onclick={() => (zoom -= 0.25)}
      >
        <Minus size={14} />
      </button>
      <output aria-label="Zoom level">{Math.round(zoom * 100)}%</output>
      <button
        type="button"
        aria-label="Zoom in"
        disabled={zoom >= 2}
        onclick={() => (zoom += 0.25)}
      >
        <Plus size={14} />
      </button>
      <button
        type="button"
        aria-label="Reset view"
        onclick={() => {
          zoom = 1;
          viewport.scrollTo(0, 0);
        }}
      >
        <RotateCcw size={14} />
      </button>
    </div>
    <div
      class="flow-scroll"
      bind:this={viewport}
      role="region"
      aria-label="Flow diagram"
      onpointerdown={startPan}
      onpointermove={panTo}
      onlostpointercapture={() => (pan = null)}
      onpointercancel={() => (pan = null)}
      onpointerup={() => (pan = null)}
    >
      <div style:width={zoom * 100 + '%'} style:min-width={36 * zoom + 'rem'}>
        <div class="flow-titles"><span>From</span><span>To</span></div>
        <svg
          viewBox={'0 0 800 ' + height}
          width="800"
          {height}
          role="group"
          aria-label={'Directed transfers between ' +
            senders.length +
            ' senders and ' +
            recipients.length +
            ' recipients'}
        >
          <defs>
            {#each colors as color, i}<marker
                id={marker + '-' + i}
                viewBox="0 0 8 8"
                refX="7"
                refY="4"
                markerWidth="7"
                markerHeight="7"
                markerUnits="userSpaceOnUse"
                orient="auto"
              >
                <path d="M0 0L8 4L0 8Z" fill={color} />
              </marker>{/each}
          </defs>
          {#each edges as edge (edge.from + edge.to)}
            {@const source = senders.indexOf(edge.from)}
            {@const colorIndex = source % colors.length}
            {@const sy = y(source, senders.length)}
            {@const ey = y(recipients.indexOf(edge.to), recipients.length)}
            {@const curve = 'M 172 ' + sy + ' C 345 ' + sy + ', 455 ' + ey + ', 628 ' + ey}
            <path
              d={curve}
              fill="none"
              stroke={colors[colorIndex]}
              stroke-width={1.6 + Math.sqrt(edge.transferCount / highest) * 4}
              opacity={activeEdge
                ? activeEdge === edge
                  ? 1
                  : 0.13
                : !highlight || highlight === edge.from || highlight === edge.to
                  ? 0.78
                  : 0.13}
              marker-end={'url(#' + marker + '-' + colorIndex + ')'}
              pointer-events="none"
            />
            <path
              d={curve}
              class="flow-hit"
              role="button"
              tabindex="0"
              fill="none"
              stroke="transparent"
              stroke-width="16"
              aria-label={edge.from +
                ' to ' +
                edge.to +
                ', ' +
                assetAmount(edge.amount, asset.decimals, asset.symbol) +
                ', ' +
                count(edge.transferCount) +
                ' transfers'}
              use:inspection.mark={edge}
            />
          {/each}
          {#each senders as account, i (account)}
            {@const cy = y(i, senders.length)}
            <a
              class:active={account === highlight ||
                account === activeEdge?.from ||
                account === activeEdge?.to}
              onpointerenter={(e) => {
                if (e.pointerType !== 'touch') hoveredAccount = account;
              }}
              onpointerleave={() => (hoveredAccount = '')}
              onfocus={() => (hoveredAccount = account)}
              onblur={() => (hoveredAccount = '')}
              href={'/address/' + account}
              aria-label={'Sender ' + account}
            >
              <title>{account}</title>
              <rect x="5" y={cy - 14} width="155" height="28" rx="7" class="node" />
              <circle cx="19" {cy} r="3" fill={colors[i % colors.length]} />
              <text x="31" y={cy + 4}>{walletLabel(account)}</text>
            </a>
          {/each}
          {#each recipients as account, i (account)}
            {@const cy = y(i, recipients.length)}
            <a
              class:active={account === highlight ||
                account === activeEdge?.from ||
                account === activeEdge?.to}
              onpointerenter={(e) => {
                if (e.pointerType !== 'touch') hoveredAccount = account;
              }}
              onpointerleave={() => (hoveredAccount = '')}
              onfocus={() => (hoveredAccount = account)}
              onblur={() => (hoveredAccount = '')}
              href={'/address/' + account}
              aria-label={'Recipient ' + account}
            >
              <title>{account}</title>
              <rect x="640" y={cy - 14} width="155" height="28" rx="7" class="node" />
              <text x="651" y={cy + 4}>{walletLabel(account)}</text>
            </a>
          {/each}
        </svg>
      </div>
    </div>
  </div>
</div>
{#if inspection.active && activeEdge}
  <ChartTooltip
    at={inspection.active}
    heading={assetAmount(activeEdge.amount, asset.decimals, asset.symbol)}
    lines={[
      'From · ' + activeEdge.from,
      'To · ' + activeEdge.to,
      count(activeEdge.transferCount) + ' transfers',
    ]}
    ondismiss={inspection.clear}
  />
{/if}
{#if selected}
  <section class="details" aria-label="Address details">
    <div>
      <h3>Address Details</h3>
      <a href={'/address/' + selected}>{selected}</a>
    </div>
    <dl>
      <div>
        <dt>Sent in visible flows</dt>
        <dd>{amount(outbound)}</dd>
      </div>
      <div>
        <dt>Received in visible flows</dt>
        <dd>{amount(inbound)}</dd>
      </div>
    </dl>
    <button type="button" onclick={() => (chosen = '')}>Clear selection</button>
  </section>
{/if}

<style>
  .flow-workspace {
    display: grid;
    grid-template-columns: minmax(150px, 19%) minmax(0, 1fr);
    border-bottom: 1px solid var(--line);
  }
  .accounts {
    padding: 12px 14px;
    border-right: 1px solid var(--line);
    min-width: 0;
  }
  h3 {
    font-size: 0.88rem;
    font-weight: 570;
  }
  h3 small,
  .details dt {
    color: var(--muted);
    font-weight: 450;
    font-size: 0.76rem;
  }
  .parties {
    display: grid;
    gap: 3px;
    max-height: 30rem;
    overflow: auto;
    margin-top: 9px;
  }
  .parties button,
  .details button {
    font-size: 0.79rem;
    color: var(--ink);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 5px;
    padding: 5px 8px;
  }
  .parties button {
    text-align: left;
    font-family: ui-monospace, monospace;
  }
  .parties button[aria-pressed='true'] {
    color: var(--blue);
    border-color: var(--blue);
    background: var(--accent-tint);
  }
  .details {
    padding: 12px 18px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    overflow-wrap: anywhere;
    font-size: 0.8rem;
  }
  .details dl {
    display: flex;
    gap: 1.4rem;
    flex-wrap: wrap;
    margin: 0;
  }
  .details dd {
    margin: 2px 0 0;
  }
  .flow-scroll {
    background: radial-gradient(var(--line) 1px, transparent 1px) 0 0/15px 15px;
  }
  @media (max-width: 750px) {
    .flow-workspace {
      grid-template-columns: 1fr;
    }
    .accounts {
      border-right: 0;
      border-bottom: 1px solid var(--line);
    }
    .parties {
      display: flex;
      overflow: auto;
    }
    .parties button {
      white-space: nowrap;
    }
  }

  .flow-scroll {
    overflow: auto;
    padding: 0.35rem 1.25rem 0.75rem;
    max-height: 36rem;
  }
  .canvas {
    min-width: 0;
  }
  .zoom {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 4px;
    padding: 6px 12px;
    color: var(--muted);
    font-size: 0.75rem;
  }
  .zoom button {
    display: grid;
    place-items: center;
    padding: 4px;
    border: 1px solid var(--line);
    border-radius: 4px;
    background: var(--panel);
    color: var(--ink);
  }
  .zoom button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .flow-hit {
    cursor: pointer;
    pointer-events: stroke;
  }
  .flow-hit:focus-visible {
    outline: none;
    stroke: var(--blue);
    stroke-opacity: 0.18;
  }
  .flow-scroll {
    cursor: grab;
    user-select: none;
  }
  .flow-scroll:active {
    cursor: grabbing;
  }
  .flow-titles {
    display: flex;
    justify-content: space-between;
    color: var(--muted);
    font-size: 0.79rem;
    font-weight: 560;
    margin: 0.25rem 0 0;
  }
  .flow-scroll svg {
    display: block;
    width: 100%;
    height: auto;
  }
  .node {
    fill: var(--paper);
    stroke: var(--line);
  }
  a.active .node,
  a:hover .node,
  a:focus .node {
    fill: var(--accent-tint);
    stroke: var(--blue);
  }
  text {
    fill: var(--blue);
    font:
      12px ui-monospace,
      monospace;
  }
</style>
