<script lang="ts">
  import { enhance } from '$app/forms';
  import { untrack } from 'svelte';
  import { FileCode2 } from '@lucide/svelte';
  import Frame from '#lib/detail/Frame.svelte';
  import type { ActionData, PageData } from './$types';
  import { evmVersions, formats } from './source-input';
  import './verification.css';
  let { data, form }: { data: PageData; form: ActionData } = $props();
  let submitting = $state(false);
  let mode = $state(untrack(() => form?.mode ?? 'json'));
  let selected = $state<{ file: File; path: string; id: number }[]>([]);
  let nextId = 0;
  function addFiles(input: HTMLInputElement) {
    for (const file of input.files ?? [])
      if (file.name.toLowerCase().endsWith('.sol'))
        selected.push({ file, path: file.webkitRelativePath || file.name, id: nextId++ });
    input.value = '';
  }
</script>

<svelte:head><title>Verify &amp; Publish · PopcatScan</title></svelte:head>
<Frame title="Verify & Publish Contract Source Code" trail="Contract verification">
  <section class="explorer-card verify-panel">
    <h2><FileCode2 size={19} /> Verify &amp; Publish</h2>
    <p>
      Use the Solidity compiler version and settings from the original deployment. Matching source
      files become public on the contract page after verification.
    </p>
    {#if !data.versions.length}
      <p role="status" class="verify-note">
        The live compiler service is currently unavailable. Reload this page to check again.
      </p>
    {/if}
    <form
      method="POST"
      enctype="multipart/form-data"
      use:enhance={({ formData }) => {
        if (mode === 'multi')
          for (const row of selected) {
            formData.append('sourceFile', row.file);
            formData.append('sourcePath', row.path);
          }
        submitting = true;
        return async ({ update }) => {
          try {
            await update();
          } finally {
            submitting = false;
          }
        };
      }}
    >
      <label>
        Contract address<input
          required
          name="address"
          value={form?.address ?? data.address}
          pattern={'0x[a-fA-F0-9]{40}'}
          maxlength="42"
          placeholder="0x…"
          spellcheck="false"
        />
      </label>
      <div class="verify-grid">
        <label>
          Compiler type<select name="mode" bind:value={mode}>
            {#each formats as [value, label]}<option {value}>{label}</option>{/each}
          </select>
        </label>
        <label>
          Compiler version<select name="compiler" required value={form?.compiler ?? ''}>
            <option value="" disabled>Select compiler version</option>
            {#each data.versions as version (version)}<option value={version}>
                v{version}
              </option>{/each}
          </select>
        </label>
      </div>
      <label>
        Contract target<input
          required
          name="contract"
          value={form?.contract ?? ''}
          maxlength="1024"
          placeholder="contracts/Token.sol:Token"
          spellcheck="false"
        /><small>Use the original source path followed by the contract name.</small>
      </label>
      {#if mode === 'json'}
        <label>
          Standard JSON input file <input type="file" name="file" accept=".json,application/json" />
          <small>
            Include all source contents and original settings (up to 4 MiB). For deployments without
            a metadata hash, preserve <code>settings.metadata.bytecodeHash = "none"</code> or
            <code>appendCBOR = false</code> as deployed.
          </small>
        </label>
        <details>
          <summary>Paste JSON instead</summary>
          <label>
            <span>Standard JSON input</span><textarea name="input" rows="9" spellcheck="false"
            ></textarea>
          </label>
        </details>
      {:else}
        <div class="verify-grid settings">
          <label>
            Optimization<select name="optimizer">
              <option value="off">No</option><option value="on">Yes</option>
            </select>
          </label>
          <label>
            Optimizer runs<input
              name="runs"
              required
              type="number"
              min="0"
              max="4294967295"
              step="1"
              value="200"
            />
          </label>
          <label>
            EVM version<select name="evm">
              <option value="">Compiler default</option>{#each evmVersions as v}<option value={v}>
                  {v}
                </option>{/each}
            </select>
          </label>
        </div>
        {#if mode === 'single'}
          <label>
            Solidity source file<input name="sourceFile" type="file" accept=".sol" /><small>
              The file is compiled using the source path in the contract target.
            </small>
          </label>
          <details>
            <summary>Paste Solidity source instead</summary><label>
              Contract source code<textarea name="sourceText" rows="10" spellcheck="false"
              ></textarea>
            </label>
          </details>
        {:else}
          <div class="verify-grid">
            <label>
              Add Solidity files<input
                type="file"
                multiple
                accept=".sol"
                onchange={(e) => addFiles(e.currentTarget)}
              />
            </label>
            <label>
              Add source directory<input
                type="file"
                multiple
                webkitdirectory
                onchange={(e) => addFiles(e.currentTarget)}
              />
            </label>
          </div>
          <small>
            Include the target contract and its imports. Edit each source path to match the
            compilation, including directory names. The combined input limit is 4 MiB.
          </small>
          {#if selected.length}<div class="source-list">
              {#each selected as row (row.id)}<div class="source-row">
                  <label>
                    Source path for {row.file.name}<input
                      required
                      bind:value={row.path}
                      maxlength="1024"
                      spellcheck="false"
                    />
                  </label>
                  <button
                    type="button"
                    class="remove"
                    onclick={() => (selected = selected.filter((s) => s.id !== row.id))}
                    aria-label={'Remove ' + row.path}
                  >
                    Remove
                  </button>
                </div>{/each}
            </div>{/if}
        {/if}
      {/if}
      <label>
        Constructor arguments (optional)
        <textarea
          name="constructorArguments"
          rows="2"
          value={form?.constructorArguments ?? ''}
          placeholder="0x…"
          spellcheck="false"
        ></textarea>
        <small>
          For an Exact Match, enter ABI-encoded hex if the constructor takes arguments.
          Leave blank for constructors without arguments or to check the runtime alone.
          Supplied arguments must match an indexed deployment transaction.
        </small>
      </label>
      {#if form?.message}<p role="alert" class="verify-note">{form.message}</p>{/if}
      <button
        class="verify-button"
        disabled={submitting || !data.versions.length || (mode === 'multi' && !selected.length)}
      >
        {submitting ? 'Submitting…' : 'Verify & Publish'}
      </button>
    </form>
  </section>
</Frame>

<style>
  .verify-grid.settings {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .source-list {
    display: grid;
    gap: 0.65rem;
  }
  .source-row {
    display: flex;
    gap: 0.5rem;
    align-items: end;
  }
  .source-row label {
    flex: 1;
    min-width: 0;
  }
  .remove {
    font: inherit;
    background: var(--panel);
    color: var(--ink);
    border: 1px solid var(--line);
    border-radius: 7px;
    padding: 9px 12px;
  }
  @media (max-width: 650px) {
    .verify-grid.settings {
      grid-template-columns: 1fr;
    }
  }
</style>
