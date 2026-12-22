<script lang="ts">
  import { onMount } from 'svelte';
  import { Plus, Tag, X } from '@lucide/svelte';

  let { address, network, chainKey }: { address: string; network: string; chainKey: string } =
    $props();
  const storageKey = $derived('popcatscan:private-label:' + chainKey + ':' + address.toLowerCase());
  let value = $state('');
  let draft = $state('');
  let message = $state('');
  let dialog: HTMLDialogElement;
  let input: HTMLInputElement;

  onMount(() => {
    try {
      value = localStorage.getItem(storageKey) || '';
    } catch {
      // Saving reports a storage error if the browser blocks access.
    }
  });

  function edit() {
    draft = value;
    message = '';
    dialog.showModal();
    input.focus();
  }

  function save(next: string) {
    const label = next.trim();
    try {
      if (label) localStorage.setItem(storageKey, label);
      else localStorage.removeItem(storageKey);
      value = label;
      dialog.close();
    } catch {
      message = 'Allow local storage in your browser to save a name tag.';
    }
  }
</script>

<button
  type="button"
  class="tag-button"
  onclick={edit}
  aria-label={value ? 'Edit private name tag' : 'Add private name tag'}
>
  {#if value}<Tag size={12} /><span>{value}</span>{:else}<Plus size={13} />Add{/if}
</button>
<dialog bind:this={dialog} aria-labelledby="private-tag-title">
  <header>
    <h2 id="private-tag-title">Private Name Tag</h2>
    <form method="dialog"><button class="close" aria-label="Close"><X size={19} /></button></form>
  </header>
  <form
    class="tag-form"
    onsubmit={(event) => {
      event.preventDefault();
      save(draft);
    }}
  >
    <div class="subject">{address}</div>
    <label for="wallet-tag">Name tag</label>
    <input
      id="wallet-tag"
      bind:this={input}
      bind:value={draft}
      maxlength="35"
      placeholder="e.g. Mining wallet"
      aria-describedby="private-tag-scope"
    />
    <p id="private-tag-scope">Saved in this browser for {network}.</p>
    {#if message}<p role="alert">{message}</p>{/if}
    <div class="actions">
      {#if value}<button class="remove" type="button" onclick={() => save('')}>
          Remove tag
        </button>{/if}
      <button type="button" onclick={() => dialog.close()}>Cancel</button>
      <button class="save" type="submit" disabled={!draft.trim()}>Save</button>
    </div>
  </form>
</dialog>

<style>
  button,
  input {
    color: var(--ink);
  }
  .tag-button {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    max-width: 100%;
    border-radius: var(--control-radius, 20px);
    border: 1px dashed var(--line);
    color: var(--ink);
    background: var(--panel);
    padding: 2px 9px;
    font-size: 0.78rem;
  }
  .tag-button span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tag-button:hover,
  .close:hover {
    background: var(--tint);
  }
  dialog {
    width: min(400px, calc(100% - 32px));
    padding: 0;
    color: var(--ink);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 12px);
    box-shadow: var(--popup-shadow, 0 15px 60px #10172230);
  }
  dialog::backdrop {
    background: #10172270;
  }
  header,
  .actions {
    display: flex;
    align-items: center;
  }
  header {
    justify-content: space-between;
    border-bottom: 1px solid var(--line);
    padding: 14px 18px;
  }
  h2 {
    font-size: 1rem;
    font-weight: 620;
  }
  .close {
    border: 0;
    padding: 3px;
    color: var(--muted);
    background: transparent;
    border-radius: var(--control-radius, 4px);
  }
  .tag-form {
    padding: 16px 18px;
    font-size: 0.84rem;
  }
  .subject {
    overflow-wrap: anywhere;
    padding-bottom: 16px;
    color: var(--muted);
  }
  label {
    display: block;
    font-weight: 580;
    margin-bottom: 4px;
  }
  input {
    width: 100%;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 6px);
    background: var(--paper);
    padding: 8px 10px;
  }
  p {
    color: var(--muted);
    font-size: 0.75rem;
    margin-top: 6px;
  }
  p[role='alert'] {
    color: var(--red);
  }
  .actions {
    justify-content: end;
    gap: 7px;
    margin-top: 18px;
  }
  .actions button {
    padding: 5px 11px;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 6px);
  }
  .actions .remove {
    margin-right: auto;
    color: var(--red);
  }
  .actions .save {
    color: #fff;
    background: var(--button-color, #0876be);
    border-color: var(--button-color, #0876be);
  }
  .actions .save:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
