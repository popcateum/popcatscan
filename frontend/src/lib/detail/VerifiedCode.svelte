<script module lang="ts">
  import type { RootContent } from 'hast';
  import { refractor } from 'refractor/core';
  import solidity from 'refractor/solidity';

  refractor.register(solidity);
  refractor.languages.insertBefore('solidity', 'keyword', {
    'solidity-keyword': {
      pattern: /\b(?:abstract|catch|error|fallback|immutable|layout|leave|override|receive|transient|try|type|unchecked|virtual)\b/,
      alias: 'keyword',
    },
  });
</script>

<script lang="ts">
  import { page } from '$app/state';
  import { BadgeCheck, Code2, FileCode2, FolderOpen, Maximize2, Search, X } from '@lucide/svelte';
  import type { VerifiedContract } from '#lib/blockchain/views.ts';
  import CopyButton from './CopyButton.svelte';
  import { datetime, num } from './format';
  let { contract }: { contract: VerifiedContract } = $props();
  const blockIndexed = $derived(
    contract.blockIndexed ??
      (page.data.overview?.latestBlock != null &&
        contract.blockNumber <= page.data.overview.latestBlock &&
        contract.blockNumber > page.data.overview.latestBlock - page.data.overview.totalBlocks),
  );
  const files = $derived(
    Object.keys(contract.sources).sort((a, b) =>
      a === contract.sourcePath ? -1 : b === contract.sourcePath ? 1 : a.localeCompare(b),
    ),
  );
  let chosen = $state('');
  let filter = $state('');
  const query = $derived(filter.trim().toLowerCase());
  const visibleFiles = $derived(files.filter((file) => file.toLowerCase().includes(query)));
  let dialog: HTMLDialogElement;
  let expanded = $state(false);
  const current = $derived(files.includes(chosen) ? chosen : (files[0] ?? ''));
  const code = $derived(contract.sources[current] ?? '');
  const highlighted = $derived(refractor.highlight(code, 'solidity').children);
  const lineNumbers = $derived(
    code
      .split('\n')
      .map((_, i) => i + 1)
      .join('\n'),
  );
  const optimizer = $derived(
    contract.settings?.optimizer as { enabled?: boolean; runs?: number } | undefined,
  );
  const metadata = $derived(
    contract.settings?.metadata as { bytecodeHash?: string; appendCBOR?: boolean } | undefined,
  );
  const license = $derived(
    contract.sources[contract.sourcePath]
      ?.match(/SPDX-License-Identifier:[ \t]*([^\r\n*]+)/)?.[1]
      ?.trim(),
  );
</script>

<section class="explorer-card verified" aria-label="Contract verification">
  <header>
    <BadgeCheck size={20} />
    <h2>Verified contract source</h2>
    <span class="match">{contract.matchType}</span>
  </header>
  {#if metadata?.bytecodeHash === 'none' || metadata?.appendCBOR === false}
    <p class="hash-note">
      This deployment has no metadata hash. Different source files can produce the same bytecode.
    </p>
  {/if}
  <dl class="specs">
    <div>
      <dt>Contract Name</dt>
      <dd>{contract.name}</dd>
    </div>
    <div>
      <dt>Compiler Version</dt>
      <dd>{contract.compiler}</dd>
    </div>
    <div>
      <dt>Optimization Enabled</dt>
      <dd>
        {optimizer?.enabled === true
          ? 'Yes' +
            (typeof optimizer.runs === 'number' ? ' with ' + num(optimizer.runs) + ' runs' : '')
          : optimizer?.enabled === false
            ? 'No'
            : 'Unavailable'}
      </dd>
    </div>
    <div>
      <dt>EVM Version</dt>
      <dd>
        {typeof contract.settings?.evmVersion === 'string'
          ? contract.settings.evmVersion
          : 'Compiler default'}
      </dd>
    </div>
    <div>
      <dt>License</dt>
      <dd>{license || 'Unspecified'}</dd>
    </div>
  </dl>
  <details class="meta">
    <summary>Verification details</summary>
    <dl class="explorer-rows">
      <div>
        <dt>Contract address</dt>
        <dd>
          <a class="explorer-code" href={'/address/' + contract.address}>{contract.address}</a>
          <CopyButton value={contract.address} label="contract address" />
        </dd>
      </div>
      <div>
        <dt>Deployment</dt>
        <dd>
          {#if contract.creationTxHash}
            <a class="explorer-code" href={'/tx/' + contract.creationTxHash}>{contract.creationTxHash}</a>
          {:else}
            Only the deployed runtime was verified.
          {/if}
        </dd>
      </div>
      {#if contract.constructorArguments}
        <div>
          <dt>Constructor arguments</dt>
          <dd class="explorer-code">
            {contract.constructorArguments === '0x' ? 'None' : contract.constructorArguments}
          </dd>
        </div>
      {/if}
      <div>
        <dt>Verified (UTC)</dt>
        <dd>{datetime(contract.verifiedAt)}</dd>
      </div>
      <div>
        <dt>Verification block</dt>
        <dd>
          {#if blockIndexed}<a href={'/block/' + (contract.blockHash || contract.blockNumber)}>
              {num(contract.blockNumber)}
            </a>{:else}{num(contract.blockNumber)}{/if}
        </dd>
      </div>
      <div>
        <dt>Runtime code hash</dt>
        <dd class="explorer-code">
          {contract.codeHash}
          <CopyButton value={contract.codeHash} label="runtime code hash" />
        </dd>
      </div>
    </dl>
  </details>
</section>
{#snippet codeTokens(nodes: RootContent[])}
  {#each nodes as node}
    {#if node.type === 'text'}{node.value}{:else if node.type === 'element'}
      <span class={node.properties.className}>{@render codeTokens(node.children)}</span>
    {/if}
  {/each}
{/snippet}

{#snippet sourceBrowser()}
  <div class="source-grid">
    <aside aria-label="Source files">
      <strong><FolderOpen size={15} /> Source files ({num(files.length)})</strong>
      {#if files.length > 1}
        <label class="file-filter">
          <Search size={13} />
          <input
            type="search"
            aria-label="Filter source files"
            placeholder="Filter files"
            bind:value={filter}
          />
        </label>
      {/if}
      {#each visibleFiles as file (file)}
        {@const pathEnd = file.lastIndexOf('/') + 1}
        <button
          type="button"
          title={file}
          aria-label={file}
          aria-pressed={file === current}
          onclick={() => (chosen = file)}
        >
          <FileCode2 size={14} />
          <span>
            {file.slice(pathEnd)}{#if pathEnd}<small>{file.slice(0, pathEnd)}</small>{/if}
          </span>
        </button>
      {:else}
        <p class="file-note">No matching files.</p>
      {/each}
    </aside>
    <div class="source-body">
      <div class="filename">
        <span>{current}</span><CopyButton value={code} label="source code" />
      </div>
      {#key current}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex (Keyboard users scroll this source pane independently.) -->
        <div class="code-pane" tabindex="0" role="region" aria-label={'Source code for ' + current}>
          <pre aria-hidden="true" class="line-numbers">{lineNumbers}</pre>
          <pre><code>{@render codeTokens(highlighted)}</code></pre>
        </div>
      {/key}
    </div>
  </div>
{/snippet}

<section class="explorer-card source">
  <header>
    <Code2 size={17} />
    <h2>Contract Source Code <small>(Solidity)</small></h2>
    {#if files.length}
      <button
        class="viewer-action"
        type="button"
        aria-haspopup="dialog"
        onclick={() => {
          expanded = true;
          dialog.showModal();
        }}
      >
        <Maximize2 size={14} /> Expand
      </button>
    {/if}
  </header>
  {#if files.length}
    {@render sourceBrowser()}
  {:else}
    <p class="file-note">No source files are available for this registration.</p>
  {/if}
  {#if contract.settings && Object.keys(contract.settings).length}<details class="meta">
      <summary>Compiler settings</summary>
      <pre class="raw"><code>{JSON.stringify(contract.settings, null, 2)}</code></pre>
    </details>{/if}
  {#if contract.immutableValues && typeof contract.immutableValues === 'object' && Object.keys(contract.immutableValues).length}<details
      class="meta"
    >
      <summary>Deployed immutable values</summary>
      <pre class="raw"><code>{JSON.stringify(contract.immutableValues, null, 2)}</code></pre>
    </details>{/if}
</section>
<dialog bind:this={dialog} aria-label="Expanded contract source" onclose={() => (expanded = false)}>
  <header>
    <Code2 size={17} />
    <h2>{contract.name}</h2>
    <button class="viewer-action" type="button" onclick={() => dialog.close()}>
      <X size={15} /> Close
    </button>
  </header>
  {#if expanded}{@render sourceBrowser()}{/if}
</dialog>

<style>
  .hash-note {
    margin: 0.75rem 1rem;
    color: var(--muted);
    font-size: 0.875rem;
  }
  header {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.45rem;
    padding: 1rem 1.2rem;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    font-size: 0.95rem;
    font-weight: 620;
    margin: 0;
  }
  h2 small {
    color: var(--muted);
    font-size: 0.8rem;
    font-weight: 400;
  }
  .verified header :global(svg) {
    color: var(--green);
  }
  .match {
    font-size: 0.73rem;
    color: var(--green);
    background: color-mix(in srgb, var(--green) 9%, var(--panel));
    padding: 0.18rem 0.45rem;
    border-radius: 0.35rem;
  }
  .specs {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, auto));
    gap: 1rem;
    padding: 1rem 1.2rem;
    margin: 0;
  }
  .specs > div {
    font-size: 0.84rem;
  }
  .specs dt {
    color: var(--muted);
  }
  .specs dd {
    margin: 0.3rem 0 0;
    font-weight: 550;
    overflow-wrap: anywhere;
  }
  .source {
    margin-top: 0.8rem;
  }
  .viewer-action {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    margin-left: auto;
    padding: 0.3rem 0.6rem;
    border: 1px solid var(--line);
    border-radius: 0.4rem;
    color: var(--ink);
    background: var(--panel);
    font-size: 0.78rem;
  }
  .viewer-action:hover,
  aside button:hover {
    background: var(--tint);
  }
  dialog {
    padding: 0;
    width: min(96vw, 100rem);
    max-width: none;
    max-height: 95dvh;
    color: var(--ink);
    border: 1px solid var(--line);
    border-radius: 0.75rem;
    background: var(--panel);
  }
  dialog::backdrop {
    background: rgb(12 25 38 / 55%);
  }
  .source-grid {
    display: grid;
    grid-template-columns: minmax(11rem, 21%) minmax(0, 1fr);
    margin: 1rem 1.2rem;
    border: 1px solid var(--line);
    border-radius: 0.55rem;
    overflow: hidden;
  }
  aside {
    background: var(--paper);
    border-right: 1px solid var(--line);
    padding: 0.55rem;
    max-height: 55vh;
    overflow: auto;
  }
  aside strong,
  aside button {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    padding: 0.4rem 0.45rem;
  }
  aside strong,
  .filename {
    font-size: 0.78rem;
    font-weight: 560;
  }
  aside button {
    display: flex;
    width: 100%;
    font: inherit;
    font-size: 0.77rem;
    overflow-wrap: anywhere;
    text-align: left;
    border: 0;
    border-radius: 0.35rem;
    color: var(--muted);
    background: none;
  }
  aside button :global(svg) {
    flex: none;
  }
  aside small {
    display: block;
    font-size: 0.68rem;
    font-weight: 400;
    color: var(--muted);
  }
  .file-filter {
    margin: 0.35rem 0 0.5rem;
    display: flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.28rem 0.45rem;
    border: 1px solid var(--line);
    border-radius: 0.35rem;
    color: var(--muted);
    background: var(--panel);
  }
  .file-filter input {
    width: 100%;
    min-width: 0;
    border: 0;
    background: transparent;
    color: var(--ink);
    font-size: 0.78rem;
  }
  .file-note {
    padding: 0.65rem;
    color: var(--muted);
    font-size: 0.82rem;
  }
  aside button[aria-pressed='true'] {
    background: var(--accent-tint);
    color: var(--blue);
  }
  .source-body {
    min-width: 0;
  }
  .filename {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    background: var(--tint);
    padding: 0.5rem 0.8rem;
    border-bottom: 1px solid var(--line);
    overflow-wrap: anywhere;
  }
  .code-pane {
    display: flex;
    align-items: flex-start;
    overflow: auto;
    max-height: 55vh;
    background: var(--panel);
  }
  .code-pane :global(.token.comment) {
    color: light-dark(#3c6c56, #8ec7a2);
  }
  .code-pane :global(.token.keyword) {
    color: light-dark(#7836a8, #d8a6f5);
  }
  .code-pane :global(.token.function) {
    color: light-dark(#1457a1, #86baff);
  }
  .code-pane :global(.token.builtin),
  .code-pane :global(.token.class-name) {
    color: light-dark(#066a78, #7dd6df);
  }
  .code-pane :global(.token.string) {
    color: light-dark(#aa373d, #ffa7a1);
  }
  .code-pane :global(.token.number),
  .code-pane :global(.token.boolean) {
    color: light-dark(#8a4d13, #efbb7e);
  }
  pre {
    font:
      0.78rem/1.65 ui-monospace,
      SFMono-Regular,
      Consolas,
      monospace;
    padding: 0.75rem 0.9rem;
    margin: 0;
  }
  .line-numbers {
    color: var(--muted);
    text-align: right;
    border-right: 1px solid var(--line);
    background: var(--paper);
    user-select: none;
  }
  dialog .code-pane,
  dialog aside {
    max-height: calc(92dvh - 8.5rem);
  }
  summary {
    cursor: pointer;
    padding: 0.78rem 1.2rem;
    font-size: 0.82rem;
    color: var(--blue);
  }
  .meta + .meta {
    border-top: 1px solid var(--line);
  }
  .raw {
    max-height: 45vh;
    overflow: auto;
    background: var(--paper);
  }
  @media (max-width: 700px) {
    .specs {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .source-grid {
      grid-template-columns: 1fr;
    }
    .source-grid {
      margin: 0.75rem;
    }
    aside,
    dialog aside {
      border-right: 0;
      border-bottom: 1px solid var(--line);
      max-height: 9rem;
    }
    dialog .code-pane {
      max-height: calc(92dvh - 17.5rem);
      min-height: 7rem;
    }
  }
</style>
