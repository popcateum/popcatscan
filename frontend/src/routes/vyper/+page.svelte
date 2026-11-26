<script lang="ts">
  import { enhance } from '$app/forms';
  import { untrack } from 'svelte';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import CopyButton from '#lib/detail/CopyButton.svelte';
  import type { ActionData } from './$types';
  let { form }: { form: ActionData } = $props();
  let source = $state(untrack(() => form?.source ?? '')),
    version = $state(untrack(() => form?.version ?? '0.4.3')),
    busy = $state(false);
  const sample =
    '@external\n@pure\ndef double_value(n: uint256) -> uint256:\n    return n * 2\n';
  const current = $derived(form?.source === source && form?.version === version);
</script>

<ToolFrame
  title="Vyper Online Compiler"
  description="Compile Vyper source code and inspect its ABI, bytecode and runtime bytecode."
>
  <form
    class="more-card more-form"
    method="post"
    use:enhance={() => {
      busy = true;
      return async ({ update }) => {
        try {
          await update({ reset: false });
        } finally {
          busy = false;
        }
      };
    }}
  >
    <label class="more-field">
      Select Compiler Version<select name="version" bind:value={version}>
        <option value="0.4.3">vyper:0.4.3</option><option value="0.4.2">vyper:0.4.2</option>
      </select>
    </label>
    <label class="more-field">
      Enter Source Code<textarea
        required
        rows="13"
        name="source"
        bind:value={source}
        placeholder="Enter Vyper source code"
        spellcheck="false"></textarea>
    </label>
    <div class="buttons">
      <button class="more-button" disabled={busy}>{busy ? 'Compiling…' : 'Compile'}</button><button
        class="more-button secondary"
        type="button"
        onclick={() => (source = sample)}
      >
        Load example
      </button><button class="more-button secondary" type="button" onclick={() => (source = '')}>
        Reset
      </button>
    </div>
  </form>
  {#if current && form?.error}<pre class="more-error" role="alert">{form.error}</pre>{/if}
  {#if current && form?.artifacts}
    {#each [['Contract ABI', form.artifacts.abi], ['Bytecode', form.artifacts.bytecode], ['Runtime bytecode', form.artifacts.runtime]] as [label, output]}
      <section class="more-card artifact">
        <h2>{label}<CopyButton value={output} {label} /></h2>
        <pre>{output}</pre>
      </section>
    {/each}
  {/if}
</ToolFrame>

<style>
  .buttons,
  h2 {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  textarea,
  pre {
    font-family: ui-monospace, monospace;
  }
  .artifact,
  .more-error {
    margin-top: 15px;
  }
  h2 {
    font-size: 1rem;
    margin-bottom: 8px;
  }
  .artifact pre,
  .more-error {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    max-height: 20rem;
    overflow: auto;
  }
</style>
