<script lang="ts">
  import { diffLines } from 'diff';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  let leftFile = $state(''),
    rightFile = $state(''),
    limit = $state(250),
    onlyChanges = $state(false);
  const left = $derived(data.left.result),
    right = $derived(data.right.result);
  const oldFile = $derived(
    left && Object.hasOwn(left.files, leftFile) ? leftFile : (left?.main ?? ''),
  );
  const newFile = $derived(
    right && Object.hasOwn(right.files, rightFile) ? rightFile : (right?.main ?? ''),
  );
  const diff = $derived.by(() => {
    if (!left || !right) return null;
    const chunks = diffLines(left.files[oldFile] ?? '', right.files[newFile] ?? '', {
      timeout: 500,
      stripTrailingCr: true,
    });
    if (!chunks) return null;
    let old = 0,
      now = 0,
      added = 0,
      removed = 0;
    const rows = [];
    for (const part of chunks) {
      const lines = part.value.split('\n');
      if (lines.at(-1) === '') lines.pop();
      for (const text of lines) {
        const a = part.added ? '' : ++old,
          b = part.removed ? '' : ++now;
        if (part.added) added++;
        if (part.removed) removed++;
        if (!onlyChanges || part.added || part.removed)
          rows.push({ a, b, text, kind: part.added ? 'add' : part.removed ? 'del' : 'same' });
      }
    }
    return { rows, added, removed };
  });
</script>

<ToolFrame
  title="Contract Diff Checker"
  sidebar={false}
  description="Compare source files from two verified contract deployments."
>
  <form method="get" class="more-card more-form">
    <div class="pair">
      {#each [['a1', 'Original contract', data.a1], ['a2', 'Contract to compare', data.a2]] as [name, label, value]}
        <label class="more-field">
          {label}<input
            required
            {name}
            {value}
            pattern={'0x[0-9a-fA-F]{40}'}
            list="diff-contracts"
            placeholder="0x…"
          />
        </label>{/each}
    </div>
    <datalist id="diff-contracts">
      {#each data.choices as c}<option value={c.address}>{c.name}</option>{/each}
    </datalist>
    <button class="more-button">Compare</button>
  </form>
  {#if data.left.issue || data.right.issue}<p role="alert" class="more-error">
      {data.left.issue || data.right.issue}
    </p>{/if}
  {#if left && right}<section class="more-card comparison">
      <div class="pair">
        <label class="more-field">
          {left.name}<select
            value={oldFile}
            onchange={(e) => {
              leftFile = e.currentTarget.value;
              limit = 250;
            }}
          >
            {#each Object.keys(left.files) as key}<option value={key}>{key}</option>{/each}
          </select>
        </label>
        <label class="more-field">
          {right.name}<select
            value={newFile}
            onchange={(e) => {
              rightFile = e.currentTarget.value;
              limit = 250;
            }}
          >
            {#each Object.keys(right.files) as key}<option value={key}>{key}</option>{/each}
          </select>
        </label>
      </div>
      {#if diff}<div class="legend">
          <strong>
            {diff.added || diff.removed
              ? '+' + diff.added + ' additions · −' + diff.removed + ' deletions'
              : 'Identical source files'}
          </strong><label><input type="checkbox" bind:checked={onlyChanges} /> Changes only</label>
        </div>
        <div class="lines" role="region" aria-label="Source differences">
          <table>
            <tbody>
              {#each diff.rows.slice(0, limit) as row}<tr class={row.kind}>
                  <td>{row.a}</td><td>{row.b}</td><td>
                    {row.kind === 'add' ? '+' : row.kind === 'del' ? '−' : ' '}
                  </td><td><code>{row.text}</code></td>
                </tr>{/each}
            </tbody>
          </table>
        </div>
        {#if diff.rows.length > limit}<button
            class="more-button secondary"
            onclick={() => (limit += 500)}
          >
            Show more lines
          </button>{/if}
      {:else}<p class="more-muted">
          These files are too large for an interactive line comparison. Select smaller source files.
        </p>{/if}
    </section>{/if}
</ToolFrame>

<style>
  .pair {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1rem;
  }
  .legend {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 8px;
    margin: 15px 0;
    font-size: 0.84rem;
  }
  .comparison,
  .more-error {
    margin-top: 16px;
  }
  .lines {
    max-height: 65vh;
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: 6px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font: 12px/1.7 monospace;
  }
  td {
    padding: 0 0.35rem;
    white-space: pre;
  }
  td:first-child,
  td:nth-child(2) {
    width: 3em;
    text-align: right;
    color: var(--muted);
    border-right: 1px solid var(--line);
  }
  td:nth-child(3) {
    width: 1em;
  }
  .add {
    background: color-mix(in srgb, var(--green) 13%, var(--panel));
  }
  .del {
    background: color-mix(in srgb, var(--red) 13%, var(--panel));
  }
  .lines + button {
    margin-top: 9px;
  }
  @media (max-width: 650px) {
    .pair {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
