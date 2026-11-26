<script lang="ts">
  import { invalidate } from '$app/navigation';
  import { LayoutGrid, X } from '@lucide/svelte';
  import { feedCookie, feedNames, feedPair, type FeedKind } from './dashboard';
  let { kind, position }: { kind: FeedKind; position: number } = $props();
  const id = $props.id();
  let dialog: HTMLDialogElement;
  let chosen = $state<FeedKind>('blocks'),
    saving = $state(false);
  let message = $state('');
  async function save(event: SubmitEvent) {
    event.preventDefault();
    saving = true;
    try {
      const prefix = feedCookie + '=';
      const current = document.cookie
        .split('; ')
        .find((c) => c.startsWith(prefix))
        ?.slice(prefix.length);
      const pair = feedPair(current?.replace(/%2c/gi, ','));
      if (pair[1 - position] === chosen) pair[1 - position] = kind;
      pair[position] = chosen;
      const value = prefix + encodeURIComponent(pair.join(','));
      document.cookie =
        value +
        '; Path=/; Max-Age=31536000; SameSite=Lax' +
        (location.protocol === 'https:' ? '; Secure' : '');
      if (!document.cookie.split('; ').includes(value)) throw new Error();
      await invalidate('explorer:dashboard');
      dialog.close();
    } catch {
      message = 'Unable to save this preference in your browser.';
    } finally {
      saving = false;
    }
  }
</script>

<button
  class="trigger"
  type="button"
  aria-label={'Customize ' + feedNames[kind]}
  onclick={() => {
    chosen = kind;
    message = '';
    dialog.showModal();
  }}
>
  <LayoutGrid size={13} /> Customize
</button>
<dialog bind:this={dialog} aria-labelledby={id}>
  <form onsubmit={save}>
    <header>
      <h2 {id}>Customize dashboard card</h2>
      <button type="button" aria-label="Close" onclick={() => dialog.close()}>
        <X size={18} />
      </button>
    </header>
    {#if message}<p class="error" role="alert">{message}</p>{/if}
    <fieldset>
      <legend>Choose a feed</legend>
      {#each Object.entries(feedNames) as [value, label]}
        <label><input type="radio" name="kind" {value} bind:group={chosen} /> {label}</label>
      {/each}
    </fieldset>
    <footer>
      <button type="button" onclick={() => dialog.close()}>Cancel</button><button
        class="save"
        disabled={saving}
      >
        Save changes
      </button>
    </footer>
  </form>
</dialog>

<style>
  button {
    font: inherit;
    border: 1px solid var(--line);
    background: var(--panel);
    color: var(--ink);
    border-radius: 6px;
    padding: 5px 9px;
    font-size: 0.785rem;
  }
  button:hover {
    background: var(--tint);
  }
  .trigger {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  dialog {
    width: min(420px, calc(100% - 24px));
    padding: 0;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--panel);
    color: var(--ink);
    box-shadow: var(--shadow);
  }
  dialog::backdrop {
    background: #081d3577;
  }
  header,
  footer {
    display: flex;
    align-items: center;
    padding: 14px 16px;
  }
  header {
    border-bottom: 1px solid var(--line);
    justify-content: space-between;
  }
  h2 {
    font-size: 1rem;
    font-weight: 500;
  }
  header button {
    border: 0;
  }
  fieldset {
    border: 0;
    margin: 0;
    padding: 16px;
    display: grid;
    gap: 8px;
  }
  legend {
    float: left;
    width: 100%;
    padding: 0 0 7px;
    font-size: 0.85rem;
    color: var(--muted);
  }
  label {
    display: flex;
    align-items: center;
    gap: 9px;
    border: 1px solid var(--line);
    border-radius: 7px;
    padding: 9px;
    cursor: pointer;
  }
  input {
    accent-color: var(--primary);
  }
  footer {
    justify-content: flex-end;
    gap: 6px;
    border-top: 1px solid var(--line);
    background: var(--tint);
  }
  .error {
    color: var(--red);
    padding: 8px 16px;
  }
  .save {
    background: var(--primary);
    color: white;
    border-color: var(--primary);
  }
</style>
