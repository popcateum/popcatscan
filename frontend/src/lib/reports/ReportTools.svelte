<script lang="ts">
  import { Ellipsis, Flag, ShieldAlert } from '@lucide/svelte';
  let {
    kind,
    address,
    tokenId = '',
    notices = [],
    live = true,
  }: {
    kind: string;
    address: string;
    tokenId?: string;
    notices?: string[];
    live?: boolean;
  } = $props();
  const name = $derived(
    kind === 'nft' ? 'NFT item' : kind === 'collection' ? 'NFT collection' : kind,
  );
  const url = $derived('/report?' + new URLSearchParams({ kind, address, tokenId }));
</script>

{#if live || notices.length}
  <div class="report-toolbar">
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
    {#if live}<details>
        <summary aria-label={'More actions for this ' + name} title="More actions">
          <Ellipsis size={18} />
        </summary>
        <div class="report-options">
          <a href={url}><Flag size={15} /> Report this {name}</a><a href="/report?view=mine">
            My reports
          </a>
        </div>
      </details>{/if}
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
    border-radius: 7px;
    background: var(--card);
    color: var(--muted);
  }
  .report-toolbar summary::-webkit-details-marker {
    display: none;
  }
  .report-options {
    z-index: 12;
    position: absolute;
    right: 0;
    top: 100%;
    min-width: 172px;
    background: var(--card, #fff);
    box-shadow: 0 4px 16px #0002;
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 4px;
  }
  .report-options a {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 8px;
    color: var(--ink);
    font-size: 0.84rem;
    white-space: nowrap;
  }
  .report-options a:hover {
    background: var(--tint);
  }
  .review-notice {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.85rem;
    padding: 0.65rem 0.9rem;
    border: 1px solid #d7aa4a;
    border-radius: 8px;
    background: color-mix(in srgb, #f2b941 10%, var(--card));
    color: var(--ink);
  }
  .review-notice :global(svg) {
    flex: none;
  }
</style>
