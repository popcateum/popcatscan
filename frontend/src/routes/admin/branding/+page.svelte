<script lang="ts">
  import { defaultSiteLogo, defaultFavicon } from '#lib/design.ts';
  import ImagePicker from '#lib/assets/ImagePicker.svelte';
  import { onMount } from 'svelte';
  let ready = $state(false);
  onMount(() => {
    ready = true;
  });
  import type { PageData } from './$types';
  import { invalidateAll } from '$app/navigation';
  import type { AssetSlot } from '#lib/admin/settings.ts';
  import { DEFAULT_HEADER_TITLE } from '#lib/network.ts';
  import { runAdmin as settingsAction } from '#lib/admin/client.ts';
  import { convertProjectLogo } from '#lib/assets/project-logo.ts';
  import { Network } from '@lucide/svelte';
  import '#lib/admin/settings.css';
  let { data }: { data: PageData } = $props();
  const s = $derived(data.settings);
  const slots: { key: AssetSlot; name: string; hint: string }[] = [
    { key: 'siteLogo', name: 'Explorer logo', hint: 'Header and footer' },
    {
      key: 'chainLogo',
      name: 'Chain logo',
      hint: 'Network selector, overview and wallet balances',
    },
    { key: 'favicon', name: 'Favicon', hint: 'Browser tab' },
  ];
  let filenames = $state<Partial<Record<AssetSlot, string>>>({});
  let headerTitle = $state(''),
    displayName = $state(''),
    currency = $state(''),
    uploads = $state<Partial<Record<AssetSlot, string | null>>>({}),
    busy = $state(false),
    notice = $state(''),
    failed = $state(false),
    converting = $state(false);
  $effect(() => {
    headerTitle = s.branding.headerTitle ?? DEFAULT_HEADER_TITLE;
    displayName = s.branding.displayName ?? s.defaults.chainName;
    currency = s.branding.currencySymbol ?? s.defaults.currencySymbol;
    uploads = {};
    filenames = {};
  });
  const shown = (slot: AssetSlot) =>
    Object.hasOwn(uploads, slot)
      ? uploads[slot]
        ? 'data:image/webp;base64,' + uploads[slot]
        : null
      : s.branding[slot];
  async function choose(slot: AssetSlot, source: File) {
    converting = true;
    failed = false;
    notice = '';
    try {
      const file = await convertProjectLogo(source, new AbortController().signal);
      uploads[slot] = file.base64;
      filenames[slot] = source.name;
    } catch (e) {
      failed = true;
      notice = e instanceof Error ? e.message : 'Image conversion failed.';
    } finally {
      converting = false;
    }
  }
  async function publish(name: string, args: Record<string, unknown>) {
    if (busy || converting) return;
    busy = true;
    failed = false;
    notice = '';
    try {
      const v = await settingsAction(name, { ...args, expectedRevision: s.branding.revision });
      await invalidateAll();
      notice = 'Revision ' + v.revision + ' published.';
    } catch (e) {
      failed = true;
      notice = e instanceof Error ? e.message : 'Could not publish branding.';
    } finally {
      busy = false;
    }
  }
</script>

<svelte:head><title>Branding | PopcatScan Admin</title></svelte:head>
<div class="settings-stack" inert={!ready}>
  <h1 class="settings-heading">Branding</h1>
  {#if notice}<div class="settings-msg" class:error={failed} role="status">{notice}</div>{/if}
  <form
    class="settings-stack"
    onsubmit={(e) => {
      e.preventDefault();
      void publish('publish_branding', {
        headerTitle: headerTitle.trim() || null,
        displayName: displayName.trim() || null,
        currencySymbol: currency.trim() || null,
        ...uploads,
      });
    }}
  >
    <section class="settings-box">
      <h2>Explorer and network identity</h2>
      <div class="settings-grid">
        <label class="field">
          Header title<input
            bind:value={headerTitle}
            maxlength="64"
            placeholder={DEFAULT_HEADER_TITLE}
          />
        </label>
        <label class="field">
          Network display name<input
            bind:value={displayName}
            maxlength="80"
            placeholder={s.defaults.chainName}
          />
        </label>
        <label class="field">
          Native currency symbol<input
            bind:value={currency}
            maxlength="12"
            placeholder={s.defaults.currencySymbol}
          />
        </label>
      </div>
    </section>
    <section class="settings-box">
      <h2>Brand assets</h2>
      <div class="settings-grid">
        {#each slots as slot}<div class="asset-card">
            <strong>{slot.name}</strong><small class="settings-muted">{slot.hint}</small>
            <div class="asset-image">
              {#if shown(slot.key)}<img
                  src={shown(slot.key) as string}
                  width="48"
                  height="48"
                  alt={slot.name}
                />{:else if slot.key === 'chainLogo'}<Network size={35} />{:else}<img
                  src={slot.key === 'favicon' ? defaultFavicon : defaultSiteLogo}
                  width="48"
                  height="48"
                  alt="Default explorer mark"
                />{/if}
            </div>
            <ImagePicker
              label={'Choose ' + slot.name.toLowerCase()}
              accept="image/png,image/jpeg,image/gif,image/webp"
              disabled={converting || busy}
              filename={filenames[slot.key]}
              describedBy="brand-image-help"
              onselect={(file) => choose(slot.key, file)}
            />
            <button
              type="button"
              class="settings-secondary"
              disabled={!shown(slot.key) || busy || converting}
              onclick={() => {
                uploads[slot.key] = null;
                delete filenames[slot.key];
              }}
            >
              Use default
            </button>
          </div>{/each}
      </div>
      <p class="settings-hint" id="brand-image-help">
        Choose a PNG, JPEG, GIF or WebP up to 10 MiB. The explorer saves a static square WebP up to
        512 pixels.
      </p>
    </section>
    <section class="settings-box">
      <h2>Preview</h2>
      <div class="settings-grid">
        {#each ['Light', 'Dark'] as theme}<div class="preview" class:dark={theme === 'Dark'}>
            <small>{theme}</small>
            <div class="identity">
              <img src={shown('siteLogo') || defaultSiteLogo} alt="" width="30" height="30" />
              <span class="header-title">{headerTitle.trim() || DEFAULT_HEADER_TITLE}</span>
            </div>
            <div class="identity">
              {#if shown('chainLogo')}<img
                  src={shown('chainLogo') as string}
                  width="16"
                  height="16"
                  alt=""
                />{:else}<Network size={16} />{/if}{displayName || s.defaults.chainName} · {currency ||
                s.defaults.currencySymbol}
            </div>
          </div>{/each}
      </div>
      <div class="settings-actions">
        <button class="settings-save" disabled={busy || converting}>
          {converting ? 'Preparing image…' : 'Publish branding'}
        </button><span class="settings-muted">Current revision {s.branding.revision}</span>
      </div>
    </section>
  </form>
  <section class="settings-box">
    <h2>Published revisions</h2>
    <div class="settings-scroll">
      <table class="settings-table">
        <thead>
          <tr>
            <th>Revision</th>
            <th>Header title</th>
            <th>Published by</th>
            <th>Published at (UTC)</th>
            <th></th>
          </tr>
        </thead><tbody>
          {#each s.brandHistory as rev}<tr>
              <td>{rev.revision}</td>
              <td class="revision-title">{rev.headerTitle ?? DEFAULT_HEADER_TITLE}</td>
              <td>{rev.actor}</td>
              <td>{new Date(rev.at).toISOString()}</td>
              <td>
                {#if rev.revision === s.branding.revision}Current{:else}<button
                    class="settings-secondary"
                    disabled={busy || converting}
                    onclick={() => publish('restore_branding', { restoreRevision: rev.revision })}
                  >
                    Restore revision {rev.revision}
                  </button>{/if}
              </td>
            </tr>{/each}
        </tbody>
      </table>
    </div>
  </section>
</div>

<style>
  .asset-card {
    display: grid;
    gap: 0.6rem;
    min-width: 0;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 8px);
    padding: 0.85rem;
  }
  .asset-card button {
    justify-self: start;
  }
  .asset-image {
    height: 64px;
    display: flex;
    align-items: center;
  }
  .asset-card small {
    display: block;
  }
  .preview {
    border-radius: var(--control-radius, 8px);
    padding: 1rem;
    border: 1px solid #d7dfe9;
    background: #fff;
    color: #222;
  }
  .preview.dark {
    background: #17212d;
    color: #e6ebf2;
    border-color: #25364a;
  }
  .preview small {
    opacity: 0.75;
  }
  .identity {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    margin-top: 0.7rem;
  }
  .identity img {
    flex: none;
  }
  .header-title {
    font-size: 1.35rem;
    font-weight: 400;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .revision-title {
    overflow-wrap: anywhere;
  }
  :global(:where([data-design='popcateum'])) {
    .preview {
      background: #cccbcf;
      color: var(--navy);
    }
    .preview.dark {
      background: #2a283b;
      color: #f5f1ff;
      border-color: #555168;
    }
    .asset-image img,
    .identity img {
      object-fit: contain;
      flex: none;
    }
    .header-title {
      font: 1rem/1.3 var(--brand);
      letter-spacing: -0.055em;
      text-transform: uppercase;
    }
  }
</style>
