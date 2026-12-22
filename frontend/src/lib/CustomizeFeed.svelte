<script lang="ts">
  import { invalidate } from '$app/navigation';
  import { popcateum } from './design.ts';
  import { LayoutGrid, X } from '@lucide/svelte';
  import PixelIcon from './PixelIcon.svelte';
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
  class="trigger bevel"
  type="button"
  aria-label={'Customize ' + feedNames[kind]}
  onclick={() => {
    chosen = kind;
    message = '';
    dialog.showModal();
  }}
>
  {#if popcateum}<PixelIcon name="grid" size={16} /><span>Customize</span>
  {:else}<LayoutGrid size={13} /> Customize{/if}
</button>
<dialog class="window" bind:this={dialog} aria-labelledby={id}>
  <form onsubmit={save}>
    <header class="titlebar">
      <h2 {id}>Customize dashboard card</h2>
      <button class="bevel" type="button" aria-label="Close" onclick={() => dialog.close()}>
        {#if popcateum}<PixelIcon name="close" size={17} />{:else}<X size={18} />{/if}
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
      <button class="bevel" type="button" onclick={() => dialog.close()}>Cancel</button><button
        class="save bevel"
        disabled={saving}
      >
        Save changes
      </button>
    </footer>
  </form>
</dialog>

<style>
  header {
    justify-content: space-between;
  }
  fieldset {
    border: 0;
    margin: 0;
    display: grid;
  }
  legend {
    float: left;
    width: 100%;
  }
  label {
    display: flex;
    align-items: center;
    cursor: pointer;
  }
  footer {
    justify-content: flex-end;
  }
  .error {
    color: var(--red);
  }

  :global(:where([data-design='classic'])) {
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
    }
    h2 {
      font-size: 1rem;
      font-weight: 500;
    }
    header button {
      border: 0;
    }
    fieldset {
      padding: 16px;
      gap: 8px;
    }
    legend {
      padding: 0 0 7px;
      font-size: 0.85rem;
      color: var(--muted);
    }
    label {
      gap: 9px;
      border: 1px solid var(--line);
      border-radius: 7px;
      padding: 9px;
    }
    input {
      accent-color: var(--primary);
    }
    footer {
      gap: 6px;
      border-top: 1px solid var(--line);
      background: var(--tint);
    }
    .error {
      padding: 8px 16px;
    }
    .save {
      background: var(--primary);
      color: white;
      border-color: var(--primary);
    }
  }

  :global(:where([data-design='popcateum'])) {
    button {
      display: flex;
      align-items: center;
      gap: 5px;
      padding: 0.25rem 0.65rem;
      font: 0.81rem/1.5 var(--mono);
    }
    .trigger,
    header button {
      padding: 0.12rem 0.4rem;
      font-size: 0.74rem;
    }
    dialog {
      width: min(28rem, calc(100% - 2rem));
    }
    dialog::backdrop {
      background: #100d4077;
    }
    fieldset {
      padding: 1.2rem;
      gap: 0.4rem;
    }
    legend {
      padding: 0 0 0.4rem;
    }
    label {
      gap: 0.6rem;
      border: 2px solid;
      border-color: var(--inset-edge);
      background: var(--panel);
      padding: 0.5rem;
    }
    label:has(input:checked) {
      color: var(--blue);
      background: var(--accent-tint);
    }
    footer {
      display: flex;
      gap: 0.65rem;
      padding: 0 1.2rem 1.2rem;
    }
    .error {
      padding: 0.5rem 1rem;
    }
    .save {
      background: var(--mint);
      color: var(--navy);
    }
    @media (max-width: 460px) {
      .trigger span {
        display: none;
      }
      .trigger {
        padding: 0.24rem;
      }
    }
  }
</style>
