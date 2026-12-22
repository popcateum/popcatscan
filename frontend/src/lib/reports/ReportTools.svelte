<script lang="ts">
  import { afterNavigate } from '$app/navigation';
  import { Ellipsis, Flag, ShieldAlert } from '@lucide/svelte';
  import type { Snippet } from 'svelte';
  let {
    kind,
    address,
    tokenId = '',
    notices = [],
    live = true,
    controls,
    actions,
  }: {
    kind: string;
    address: string;
    tokenId?: string;
    notices?: string[];
    live?: boolean;
    controls?: Snippet;
    actions?: Snippet;
  } = $props();
  const name = $derived(
    kind === 'nft' ? 'NFT item' : kind === 'collection' ? 'NFT collection' : kind,
  );
  const url = $derived('/report?' + new URLSearchParams({ kind, address, tokenId }));
  let menu = $state<HTMLDetailsElement>();
  let trigger = $state<HTMLElement>();

  afterNavigate(() => {
    if (menu) menu.open = false;
  });

  function closeOutside(event: PointerEvent) {
    if (menu?.open && event.target instanceof Node && !menu.contains(event.target))
      menu.open = false;
  }

  function closeOnEscape(event: KeyboardEvent) {
    if (menu?.open && event.key === 'Escape') {
      const restoreFocus = menu.contains(document.activeElement);
      menu.open = false;
      if (restoreFocus) trigger?.focus();
    }
  }
</script>

<svelte:window onpointerdown={closeOutside} onkeydown={closeOnEscape} />
{#if live || notices.length || controls}
  <div class="report-toolbar" class:with-controls={!!controls}>
    {#if notices.length}<div class="review-notice" role="note">
        <ShieldAlert size={16} />
        <span>
          {notices.includes('hide_link')
            ? 'The project website is hidden following a community report.'
            : notices.includes('hide_image')
              ? 'The image is hidden following a community report.'
              : 'Review this asset carefully. PopcatScan has issued a community warning.'}
        </span>
      </div>{/if}
    {#if controls}<div class="toolbar-controls">{@render controls()}</div>{/if}
    {#if live}
      <details bind:this={menu}>
        <summary
          bind:this={trigger}
          aria-label={actions ? 'More project actions' : 'More actions for this ' + name}
          title="More actions"
        >
          <Ellipsis size={18} aria-hidden="true" />
        </summary>
        <div class="report-options">
          {#if actions}<div class="additional-actions">{@render actions()}</div>{/if}
          <a href={url}><Flag size={15} /> Report this {name}</a>
          <a href="/report?view=mine">My reports</a>
        </div>
      </details>
    {/if}
  </div>
{/if}

<style>
  .report-toolbar {
    display: flex;
    gap: 0.6rem;
    align-items: center;
    justify-content: flex-end;
    margin: 0 0 0.7rem;
  }
  .report-toolbar.with-controls {
    flex-wrap: wrap;
    gap: 0.42rem;
  }
  .toolbar-controls {
    flex: 1;
    min-width: 0;
  }
  .with-controls .review-notice {
    flex: 1 0 100%;
  }
  .report-toolbar details {
    position: relative;
    flex: 0 0 auto;
  }
  .report-toolbar summary {
    display: grid;
    place-items: center;
    list-style: none;
    cursor: pointer;
    width: 32px;
    height: 30px;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 7px);
    background: var(--panel);
    color: var(--ink);
  }
  .report-toolbar summary:hover,
  .report-toolbar details[open] summary {
    background: var(--tint);
  }
  .report-toolbar summary::-webkit-details-marker {
    display: none;
  }
  .report-options {
    z-index: 12;
    position: absolute;
    inset-inline-end: 0;
    top: calc(100% + 0.3rem);
    width: max-content;
    min-width: 172px;
    max-width: calc(100vw - 2.5rem);
    background: var(--panel);
    box-shadow: var(--popup-shadow, 0 4px 16px #0002);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 8px);
    padding: 4px;
  }
  .report-options :global(a) {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 8px;
    color: var(--ink);
    font-size: 0.84rem;
    border-radius: var(--control-radius, 5px);
  }
  .report-options :global(a:hover) {
    background: var(--tint);
    text-decoration: none;
  }
  .report-options :global(svg) {
    flex: none;
  }
  .additional-actions {
    border-bottom: 1px solid var(--line);
    margin-bottom: 0.2rem;
    padding-bottom: 0.2rem;
  }
  .review-notice {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.85rem;
    padding: 0.65rem 0.9rem;
    border: 1px solid #d7aa4a;
    border-radius: var(--control-radius, 8px);
    background: color-mix(in srgb, #f2b941 10%, var(--panel));
    color: var(--ink);
  }
  .review-notice :global(svg) {
    flex: none;
  }
</style>
