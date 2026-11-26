<script lang="ts">
  import { untrack } from 'svelte';
  import { BookOpenText } from '@lucide/svelte';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import { askReader, readerModels, readerProviders, type Provider } from '#lib/more/reader.ts';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  let provider = $state<Provider>('OpenAI'),
    key = $state(''),
    model = $state(''),
    models = $state<string[]>([]),
    tokens = $state(1200),
    question = $state(''),
    answer = $state(''),
    issue = $state(''),
    busy = $state(false);
  let currentFile = $state(''),
    manual = $state(''),
    boundAddress = $state(untrack(() => data.address));
  const file = $derived(
    data.result && Object.hasOwn(data.result.files, currentFile)
      ? currentFile
      : (data.result?.main ?? ''),
  );
  const code = $derived(data.result?.files[file] ?? manual);
  $effect(() => {
    if (data.address !== boundAddress) {
      boundAddress = data.address;
      currentFile = '';
      answer = '';
      issue = '';
      generation++;
      busy = false;
    }
  });
  let generation = 0;
  function resetProvider(next: Provider) {
    provider = next;
    key = '';
    model = '';
    models = [];
    answer = '';
    issue = '';
    generation++;
    busy = false;
  }
  async function run(mode: 'models' | 'ask') {
    if (busy) return;
    const id = ++generation;
    busy = true;
    issue = '';
    if (mode === 'ask') answer = '';
    try {
      if (mode === 'models') {
        const found = await readerModels(provider, key.trim());
        if (id === generation) {
          models = found;
          model = found.includes(model) ? model : '';
          if (!found.length) issue = 'No models were returned.';
        }
      } else {
        const text = await askReader(provider, key.trim(), model.trim(), tokens, code, question);
        if (id === generation) answer = text;
      }
    } catch (e) {
      if (id === generation)
        issue = e instanceof Error ? e.message : 'The provider could not be reached.';
    } finally {
      if (id === generation) busy = false;
    }
  }
</script>

<ToolFrame
  title="Code Reader"
  sidebar={false}
  description="Read verified contract source and ask a question about a selected file."
>
  <div class="reader">
    <aside class="more-card more-form">
      <h2><BookOpenText size={17} /> AI settings</h2>
      <label class="more-field">
        AI Provider<select
          value={provider}
          onchange={(e) => resetProvider(e.currentTarget.value as Provider)}
        >
          {#each readerProviders as name}<option value={name}>{name}</option>{/each}
        </select>
      </label>
      <label class="more-field">
        {provider} API key<input
          type="password"
          autocomplete="off"
          bind:value={key}
          placeholder="API key"
        />
      </label>
      <button
        type="button"
        class="more-button secondary"
        disabled={busy || !key.trim()}
        onclick={() => run('models')}
      >
        Load models
      </button>
      <label class="more-field">
        Model<input
          bind:value={model}
          list="reader-models"
          placeholder="Choose or enter a model ID"
        />
      </label>
      <datalist id="reader-models">
        {#each models as m}<option value={m}></option>{/each}
      </datalist>
      <label class="more-field">
        Max output tokens<input type="number" min="1" max="16384" bind:value={tokens} />
      </label>
      <p class="more-muted">
        Your key stays in this tab and authenticates requests directly to {provider}. Asking sends
        the selected source and your question to that provider.
      </p>
    </aside>
    <section class="more-card more-form">
      <form method="get" class="more-field">
        <label for="reader-address">Contract Address</label>
        <div class="load-line">
          <input
            id="reader-address"
            required
            name="a"
            pattern={'0x[0-9a-fA-F]{40}'}
            value={data.address}
            list="reader-addresses"
            placeholder="0x…"
          /><button class="more-button">Load</button>
        </div>
      </form>
      <datalist id="reader-addresses">
        {#each data.choices as c}<option value={c.address}>{c.name}</option>{/each}
      </datalist>
      {#if data.issue}<p class="more-error" role="alert">{data.issue}</p>{/if}
      {#if data.result}<label class="more-field">
          {data.result.name} · Contract file<select
            value={file}
            onchange={(e) => {
              currentFile = e.currentTarget.value;
              answer = '';
              issue = '';
              generation++;
              busy = false;
            }}
          >
            {#each Object.keys(data.result.files) as name}<option value={name}>
                {name}
              </option>{/each}
          </select>
        </label>
        <label class="more-field">
          Source Code<textarea rows="12" readonly value={code} spellcheck="false"></textarea>
        </label>
      {:else}<label class="more-field">
          Source Code<textarea
            rows="10"
            bind:value={manual}
            placeholder="// Paste contract source or load a verified address"
            spellcheck="false"></textarea>
        </label>{/if}
      <label class="more-field">
        Question<textarea
          rows="3"
          bind:value={question}
          placeholder="Which functions change the contract state?"></textarea>
      </label>
      <button
        class="more-button"
        disabled={busy ||
          !key.trim() ||
          !model.trim() ||
          !code.trim() ||
          !question.trim() ||
          !Number.isInteger(tokens) ||
          tokens < 1 ||
          tokens > 16384}
        onclick={() => run('ask')}
      >
        {busy ? 'Working…' : 'Ask question'}
      </button>
      {#if issue}<p class="more-error" role="alert">{issue}</p>{/if}
      {#if answer}<section class="answer" aria-live="polite">
          <h2>Answer</h2>
          <p>{answer}</p>
        </section>{/if}
    </section>
  </div>
</ToolFrame>

<style>
  .reader {
    display: grid;
    grid-template-columns: minmax(215px, 1fr) minmax(0, 3fr);
    gap: 16px;
  }
  aside {
    align-self: start;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 1rem;
  }
  .load-line {
    display: flex;
    gap: 8px;
    min-width: 0;
  }
  .load-line input {
    min-width: 0;
    flex: 1;
  }
  aside p {
    font-size: 0.8rem;
  }
  .answer {
    border-top: 1px solid var(--line);
    padding-top: 14px;
  }
  .answer p {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .reader textarea[readonly] {
    font:
      12px/1.6 ui-monospace,
      monospace;
  }
  @media (max-width: 700px) {
    .reader {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
