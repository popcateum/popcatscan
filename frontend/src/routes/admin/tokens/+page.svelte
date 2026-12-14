<script lang="ts">
  import TokenCell from '#lib/assets/TokenCell.svelte';
  import '#lib/assets/assets.css';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();

  function pageUrl(page: number) {
    const query = new URLSearchParams({ page: String(page) });
    if (data.search) query.set('search', data.search);
    if (data.kind !== 'all') query.set('kind', data.kind);
    return '?' + query;
  }
</script>

<svelte:head><title>Token images | PopcatScan Admin</title></svelte:head>

<div class="adm-page-head"><h1>Token images</h1></div>
<section class="adm-card" aria-label="Indexed tokens">
  <form method="GET" class="adm-controls">
    <input
      type="search"
      name="search"
      class="adm-input token-search"
      aria-label="Search indexed tokens"
      value={data.search}
      maxlength="160"
      placeholder="Name, symbol or contract address"
    />
    <select name="kind" aria-label="Token type" value={data.kind}>
      <option value="all">All tokens</option>
      <option value="ft">Fungible tokens</option>
      <option value="nft">NFT collections</option>
    </select>
    <button class="adm-button">Search</button>
  </form>
  {#if data.items.length}
    <div class="adm-table-wrap">
      <table class="adm-table">
        <thead>
          <tr><th>Token</th><th>Standard</th><th>Representative image</th></tr>
        </thead>
        <tbody>
          {#each data.items as token (token.address)}
            <tr>
              <td><TokenCell item={token} address={token.address} /></td>
              <td>{token.standard}</td>
              <td><a href={'/admin/tokens/' + token.address}>{token.hasLogo ? 'Edit image' : 'Manage image'}</a></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else}
    <p class="adm-empty">No indexed tokens match your search.</p>
  {/if}
  {#if data.page > 1 || data.hasMore}
    <nav class="adm-pagination" aria-label="Pages">
      {#if data.page > 1}<a href={pageUrl(data.page - 1)}>Previous</a>{/if}
      <span>Page {data.page}</span>
      {#if data.hasMore}<a href={pageUrl(data.page + 1)}>Next</a>{/if}
    </nav>
  {/if}
</section>

<style>
  .token-search {
    width: min(100%, 23rem);
  }
  .adm-table-wrap {
    margin-top: 1rem;
  }
  .adm-table th:last-child,
  .adm-table td:last-child {
    text-align: right;
  }
</style>
