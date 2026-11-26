<script lang="ts">
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
</script>

<ToolFrame
  title="Similar Contract Search"
  description="Find verified contracts with matching deployed bytecode or similar opcode sequences."
>
  <form method="get" class="more-card more-form">
    <label class="more-field">
      Contract address<input
        required
        name="a"
        pattern={'0x[0-9a-fA-F]{40}'}
        list="known-contracts"
        value={data.address}
        placeholder="0x…"
      />
    </label>
    <datalist id="known-contracts">
      {#each data.choices as c}<option value={c.address}>{c.name}</option>{/each}
    </datalist>
    <label class="more-field">
      Similarity level<select name="level" value={data.level}>
        {#each ['all', 'exact', 'high', 'medium', 'low'] as value}<option {value}>
            {value[0].toUpperCase() + value.slice(1)}
          </option>{/each}
      </select>
    </label>
    <button class="more-button">Search</button>
  </form>
  {#if data.issue}<p role="alert" class="more-error">{data.issue}</p>{:else if data.result}
    <section class="more-card results">
      <h2>Matching contracts</h2>
      <p class="more-muted">
        {data.result.matches} matches · {data.result.checked} of {data.result.total} other verified deployments
        compared.
      </p>
      {#if data.result.items.length}<div class="scroll">
          <table class="more-table">
            <thead>
              <tr><th>Contract</th><th>Match</th><th>Similarity</th><th></th></tr>
            </thead><tbody>
              {#each data.result.items as c}<tr>
                  <td>
                    <a href={'/contractsVerified/' + c.address}>{c.name}</a><small>
                      {c.address}
                    </small>
                  </td><td>{c.level}</td><td>{c.score}%</td><td>
                    <a href={'/contractdiffchecker?a1=' + data.address + '&a2=' + c.address}>
                      Compare source
                    </a>
                  </td>
                </tr>{/each}
            </tbody>
          </table>
        </div>{/if}
      <details>
        <summary>How similarity is measured</summary>
        <p>
          An exact match has the same runtime code hash. Other scores measure shared sequences of
          four EVM instructions, ignoring PUSH arguments. High is at least 75%, medium 50%, and low
          25%.
        </p>
      </details>
    </section>
  {/if}
</ToolFrame>

<style>
  .results,
  .more-error {
    margin-top: 16px;
  }
  .results h2 {
    font-size: 1rem;
  }
  .results p {
    margin: 7px 0;
  }
  .scroll {
    overflow: auto;
  }
  td small {
    display: block;
    color: var(--muted);
  }
  summary {
    cursor: pointer;
  }
  details {
    margin-top: 14px;
    font-size: 0.82rem;
  }
</style>
