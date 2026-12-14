<script lang="ts">
  import { invalidate } from '$app/navigation';
  import { ArrowLeft, ArrowUpRight, Coins, Layers3 } from '@lucide/svelte';
  import { onDestroy } from 'svelte';
  import { runAdmin } from '#lib/admin/client.ts';
  import ImagePicker from '#lib/assets/ImagePicker.svelte';
  import { nameOf, tokenUrl } from '#lib/assets/format.ts';
  import { convertProjectLogo, type ProjectLogo } from '#lib/assets/project-logo.ts';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();
  const token = $derived(data.token);
  let draft = $state<ProjectLogo | null>(null);
  let filename = $state('');
  let converting = $state(false);
  let pending = $state<'publish' | 'delete' | null>(null);
  let issue = $state('');
  let notice = $state('');
  let conversion: AbortController | undefined;
  const preview = $derived(draft?.base64 ?? token.logoWebp);

  onDestroy(() => conversion?.abort());

  async function choose(file: File) {
    if (converting || pending) return;
    const request = new AbortController();
    conversion = request;
    converting = true;
    draft = null;
    filename = '';
    issue = '';
    notice = '';
    try {
      draft = await convertProjectLogo(file, request.signal);
      filename = file.name;
    } catch (e) {
      if (!request.signal.aborted)
        issue = e instanceof Error ? e.message : 'The selected image could not be prepared.';
    } finally {
      conversion = undefined;
      converting = false;
    }
  }

  async function changeImage(action: 'publish' | 'delete', logoWebp?: string) {
    pending = action;
    issue = '';
    notice = '';
    try {
      await runAdmin(action === 'publish' ? 'publish_token_image' : 'delete_token_image', {
        address: token.address,
        expectedRevision: token.revision,
        logoWebp,
      });
      await invalidate('explorer:admin-token-image');
      draft = null;
      filename = '';
      notice = action === 'publish' ? 'Representative image saved.' : 'Default icon restored.';
    } catch (e) {
      issue = e instanceof Error ? e.message : 'The representative image could not be changed.';
    } finally {
      pending = null;
    }
  }

  function publish(event: SubmitEvent) {
    event.preventDefault();
    if (pending || converting || !draft) return;
    void changeImage('publish', draft.base64);
  }

  function remove() {
    if (pending || converting || !token.hasAdminImage) return;
    if (window.confirm(`Delete the representative image for ${nameOf(token)} and restore the default icon?`)) {
      void changeImage('delete');
    }
  }
</script>

<svelte:head><title>{nameOf(token)} image | PopcatScan Admin</title></svelte:head>

<div class="adm-stack">
  <a class="action-link" href="/admin/tokens"><ArrowLeft size={15} /> Token images</a>
  <div class="adm-page-head token-head">
    <div>
      <h1>{nameOf(token)}</h1>
      <span class="adm-badge">{token.standard}</span>
      <span class="adm-mono adm-muted">{token.address}</span>
    </div>
    <a class="action-link" href={tokenUrl(token.address)}>View on explorer <ArrowUpRight size={15} /></a>
  </div>

  <section class="adm-card">
    <h2>Representative image</h2>
    <form class="adm-stack" onsubmit={publish}>
      <div class="image-row">
        <div class="image-preview">
          {#if preview}
            <img width="104" height="104" src={'data:image/webp;base64,' + preview} alt={draft ? 'New image preview' : 'Current representative image'} />
          {:else if token.standard === 'ERC-20'}
            <Coins size={33} role="img" aria-label="Default token icon" />
          {:else}
            <Layers3 size={33} role="img" aria-label="Default collection icon" />
          {/if}
        </div>
        <div>
          <ImagePicker
            label="Choose image"
            accept="image/png,image/jpeg,image/gif,image/webp"
            describedBy="token-image-help"
            disabled={converting || pending !== null}
            {filename}
            onselect={choose}
          />
          <p class="adm-muted" id="token-image-help">PNG, JPEG, GIF or WebP up to 10 MiB.</p>
          {#if token.logoWebp && !token.hasLogo}
            <p class="adm-muted">The public image is hidden by a report action.</p>
          {/if}
        </div>
      </div>
      {#if issue}<div class="adm-error" role="alert">{issue}</div>{/if}
      {#if notice}<div class="adm-success" role="status">{notice}</div>{/if}
      <div class="adm-controls">
        <button class="adm-primary" disabled={!draft || converting || pending !== null}>
          {converting ? 'Preparing image…' : pending === 'publish' ? 'Saving…' : 'Save image'}
        </button>
        {#if token.hasAdminImage}
          <button
            type="button"
            class="adm-button delete-image"
            disabled={converting || pending !== null}
            onclick={remove}
          >
            {pending === 'delete' ? 'Deleting…' : 'Delete image'}
          </button>
        {/if}
      </div>
    </form>
  </section>
</div>

<style>
  .token-head { margin: 0; flex-wrap: wrap; }
  .token-head h1 { margin-bottom: 0.35rem; }
  .action-link { display: inline-flex; align-items: center; gap: 0.35rem; width: fit-content; }
  .image-row { display: flex; align-items: center; flex-wrap: wrap; gap: 1rem; }
  .image-preview {
    display: grid;
    place-items: center;
    width: 106px;
    height: 106px;
    flex: none;
    border: 1px solid var(--line);
    border-radius: 9px;
    overflow: hidden;
    background: var(--tint);
    color: var(--muted);
  }
  .image-preview img { object-fit: contain; }
  .image-row p { margin: 0.5rem 0 0; }
  .delete-image { color: var(--red); }
</style>
