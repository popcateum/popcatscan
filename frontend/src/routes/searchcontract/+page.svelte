<script lang="ts">
  import { FileText, Search, SlidersHorizontal } from '@lucide/svelte';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  const landing = $derived(!data.issue && !data.result);
  function page(n: number) {
    const q = new URLSearchParams(data.fields);
    q.set('page', String(n));
    return '?' + q;
  }
</script>

<ToolFrame title="Smart Contract Search" sidebar={false}>
  <form class="more-card more-form" class:landing method="get">
    {#if landing}
      <span class="symbol"><FileText size={25} strokeWidth={1.5} /></span>
      <p>
        Search verified smart contract source code on PopcatScan by keyword, contract or deployer
        address, creation date and block number.
      </p>
    {/if}
    <div class="more-field">
      {#if !landing}<label for="source-query">Source code or contract name</label>{/if}
      <div class="search-line">
        <input
          name="q"
          id="source-query"
          aria-label="Search smart contract source codes"
          placeholder="Search smart contract source codes"
          maxlength="240"
          value={data.fields.q ?? ''}
        /><button class="more-button" aria-label="Search">
          <Search size={17} />{#if !landing}
            Search{/if}
        </button>
      </div>
    </div>
    <details open={Object.keys(data.fields).some((k) => !['page', 'q'].includes(k))}>
      <summary><SlidersHorizontal size={14} /> Search filters</summary>
      <div class="fields">
        <label class="more-field">
          Contract address<input
            name="address"
            placeholder="0x…"
            value={data.fields.address ?? ''}
          />
        </label>
        <label class="more-field">
          Compiler version<input
            name="compiler"
            placeholder="e.g. 0.8.10"
            value={data.fields.compiler ?? ''}
          />
        </label>
        <label class="more-field">
          Deployer address<input
            name="deployer"
            placeholder="0x…"
            value={data.fields.deployer ?? ''}
          />
        </label>
        <label class="more-field">
          From creation block<input
            name="minBlock"
            type="number"
            min="0"
            value={data.fields.minBlock ?? ''}
          />
        </label>
        <label class="more-field">
          To creation block<input
            name="maxBlock"
            type="number"
            min="0"
            value={data.fields.maxBlock ?? ''}
          />
        </label>
        <label class="more-field">
          Created from (UTC)<input type="date" name="fromDate" value={data.fields.fromDate ?? ''} />
        </label>
        <label class="more-field">
          Created through (UTC)<input type="date" name="toDate" value={data.fields.toDate ?? ''} />
        </label>
      </div>
      <small class="more-muted">Deployment filters use indexed direct creation receipts.</small>
    </details>
  </form>
  {#if data.issue}<p class="more-error">{data.issue}</p>{:else if data.result}
    <section class="more-card results">
      <h2>Verified contracts</h2>
      {#each data.result.items as hit}
        <article>
          <a href={'/contractsVerified/' + hit.address}><strong>{hit.name}</strong></a>
          <a class="address" href={'/address/' + hit.address}>{hit.address}</a>
          <small>{hit.compiler.split('+')[0]} · {hit.file}</small>
          {#if hit.creationBlock !== null}<small>
              Created in <a href={'/block/' + hit.creationBlock}>block {hit.creationBlock}</a>
            </small>{/if}
          {#if hit.excerpt}<pre>{hit.excerpt}</pre>{/if}
        </article>
      {:else}<p class="more-muted">No verified contracts match these filters.</p>{/each}
      {#if data.result.page > 1 || data.result.hasMore}<nav>
          {#if data.result.page > 1}<a href={page(data.result.page - 1)}>Previous</a>{/if} Page {data
            .result.page}
          {#if data.result.hasMore}<a href={page(data.result.page + 1)}>Next</a>{/if}
        </nav>{/if}
    </section>
  {/if}
</ToolFrame>

<style>
  .landing {
    max-width: 560px;
    margin: 50px auto 70px;
    padding: 0 8px;
    border: 0;
    box-shadow: none;
    background: transparent;
    text-align: center;
  }
  .landing .symbol {
    display: grid;
    place-items: center;
    width: 64px;
    height: 64px;
    margin: 0 auto;
    border-radius: 50%;
    background: var(--line);
    border: 1px solid color-mix(in srgb, var(--muted) 25%, transparent);
  }
  .landing .search-line {
    gap: 0;
  }
  .landing .search-line input {
    border-radius: var(--control-radius, 8px 0 0 8px);
    padding: 12px;
  }
  .landing .search-line button {
    border-radius: var(--control-radius, 0 8px 8px 0);
    padding: 10px 16px;
  }
  .landing details {
    text-align: left;
  }
  .search-line {
    display: flex;
    gap: 8px;
  }
  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 14px;
    padding-top: 12px;
  }
  summary {
    cursor: pointer;
    color: var(--blue);
  }
  .results,
  .more-error {
    margin-top: 16px;
  }
  h2 {
    font-size: 1rem;
  }
  .results article {
    display: grid;
    gap: 3px;
    padding: 12px 0;
    border-top: 1px solid var(--line);
  }
  .results h2 {
    margin-bottom: 9px;
  }
  .address {
    overflow-wrap: anywhere;
  }
  .results small {
    color: var(--muted);
  }
  pre {
    overflow: auto;
    background: var(--tint);
    padding: 9px;
    margin: 4px 0 0;
    font-size: 0.8rem;
  }
  nav {
    display: flex;
    gap: 10px;
  }
</style>
