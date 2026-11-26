<script lang="ts">
  import { CircleHelp } from '@lucide/svelte';

  let { name, help, size = 13 }: { name: string; help: string; size?: number } = $props();
  const id = $props.id();
  let button: HTMLButtonElement;
  let tip: HTMLSpanElement;
  let open = $state(false);
  let pinned = false;

  function position() {
    const anchor = button.getBoundingClientRect();
    const { width, height } = tip.getBoundingClientRect();
    const edge = 8;
    const left = Math.min(
      anchor.left + (anchor.width - width) / 2,
      document.documentElement.clientWidth - width - edge,
    );
    tip.style.left = Math.max(edge, left) + 'px';
    tip.style.top = (anchor.top >= height + edge ? anchor.top - height : anchor.bottom) + 'px';
  }

  function show() {
    tip.showPopover();
    position();
  }

  $effect(() => {
    if (!open) return;
    window.addEventListener('resize', position);
    window.addEventListener('scroll', position, true);
    return () => {
      window.removeEventListener('resize', position);
      window.removeEventListener('scroll', position, true);
    };
  });
</script>

<span
  class="help"
  role="presentation"
  onpointerenter={(event) => {
    if (event.pointerType !== 'touch') show();
  }}
  onpointerleave={(event) => {
    if (event.pointerType !== 'touch' && !pinned && !button.matches(':focus-visible'))
      tip.hidePopover();
  }}
>
  <button
    type="button"
    bind:this={button}
    aria-label={'About ' + name}
    aria-describedby={id}
    popovertarget={id}
    onfocus={() => {
      if (button.matches(':focus-visible')) show();
    }}
    onblur={() => tip.hidePopover()}
    onclick={(event) => {
      event.preventDefault();
      if (pinned) tip.hidePopover();
      else {
        pinned = true;
        show();
      }
    }}
  >
    <CircleHelp {size} aria-hidden="true" />
  </button>
  <span
    bind:this={tip}
    {id}
    role="tooltip"
    popover="auto"
    onbeforetoggle={(event) => {
      open = event.newState === 'open';
      if (!open) pinned = false;
    }}
  >
    <span class="bubble">{help}</span>
  </span>
</span>

<style>
  .help {
    display: inline-flex;
    vertical-align: -2px;
    cursor: default;
  }
  button {
    display: inline-flex;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    color: var(--muted);
    cursor: default;
  }
  [role='tooltip'] {
    position: fixed;
    inset: auto;
    width: max-content;
    max-width: min(16rem, calc(100vw - 16px));
    margin: 0;
    padding: 4px 0;
    border: 0;
    background: transparent;
    color: var(--panel);
    font-size: 0.78rem;
    font-weight: 400;
    line-height: 1.45;
    text-align: left;
    text-transform: none;
    letter-spacing: normal;
    white-space: normal;
    cursor: default;
  }
  .bubble {
    display: block;
    padding: 0.45rem 0.65rem;
    border-radius: 0.35rem;
    background: var(--ink);
  }
</style>
