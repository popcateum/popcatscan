<script lang="ts">
  import type { PageData } from './$types';
  import Frame from '#lib/detail/Frame.svelte';
  import Empty from '#lib/detail/Empty.svelte';
  import Wallet from '#lib/assets/Wallet.svelte';
  import WindowFilter from '#lib/assets/WindowFilter.svelte';
  import FlowGraph from '#lib/assets/FlowGraph.svelte';
  import { assetAmount, nameOf, tokenUrl } from '#lib/assets/format.ts';
  import { count } from '#lib/format.ts';
  import '#lib/assets/assets.css';

  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>Token Flow Visualizer | PopcatScan</title></svelte:head>
<Frame title="Token Flow Visualizer" trail="Token Flow Visualizer">
  <section class="explorer-card">
    <div class="asset-intro">
      <p>
        Explore ERC-20 transfers between indexed addresses. The lines point from sender to
        recipient. Thicker lines represent more transfer events.
      </p>
    </div>
    <form class="asset-filters" action="/tokenflow" method="GET">
      <label class="asset-wide">
        Token contract
        <input
          name="contract"
          list="flow-tokens"
          placeholder="Select a token or enter its address"
          value={data.asset?.address ?? ''}
          pattern={'0[xX][0-9a-fA-F]{40}'}
          title="Enter a 0x-prefixed contract address with 40 hex characters"
          spellcheck="false"
          required
        />
      </label>
      <datalist id="flow-tokens">
        {#each data.options as token (token.address)}<option value={token.address}>
            {nameOf(token)}
          </option>{/each}
      </datalist>
      <WindowFilter value={data.days} allValue="all" />
      <label>
        Address pairs<select name="limit" value={data.limit}>
          <option value="10">Top 10</option><option value="20">Top 20</option><option value="30">
            Top 30
          </option>
        </select>
      </label>
      <button type="submit">Show flow</button>
    </form>
    {#if data.asset && data.flow}
      <h2 class="explorer-card-heading">
        <a href={tokenUrl(data.asset.address)}>{nameOf(data.asset)}</a> · {data.flow.days === null
          ? 'All indexed history'
          : data.flow.days + '-day flow'}
      </h2>
      {#if data.flow.edges.length}
        {#key data.flow}<FlowGraph asset={data.asset} edges={data.flow.edges} />{/key}
        <div class="explorer-table-scroll">
          <table>
            <thead>
              <tr>
                <th scope="col">From</th><th scope="col">To</th><th
                  scope="col"
                  class="explorer-right"
                >
                  Transfers
                </th><th scope="col" class="explorer-right">Total Amount</th>
              </tr>
            </thead><tbody>
              {#each data.flow.edges as edge (edge.from + edge.to)}<tr>
                  <td><Wallet address={edge.from} /></td><td><Wallet address={edge.to} /></td>
                  <td class="explorer-right">{count(edge.transferCount)}</td><td
                    class="explorer-right"
                  >
                    {assetAmount(edge.amount, data.asset.decimals, data.asset.symbol)}
                  </td>
                </tr>{/each}
            </tbody>
          </table>
        </div>
      {:else}<Empty
          title="No token transfers in this period"
          body={data.days === 'all'
            ? 'Choose another indexed token.'
            : 'Choose a longer period or another indexed token.'}
        />
        {#if data.days !== 'all' && data.asset.transferCount > 0}
          <p class="all-history">
            <a
              href={'/tokenflow?' +
                new URLSearchParams({
                  contract: data.asset.address,
                  days: 'all',
                  limit: data.limit,
                })}
            >
              View flow for all indexed history
            </a>
          </p>
        {/if}
      {/if}
    {:else}<Empty
        title="No indexed ERC-20 tokens"
        body="The flow diagram will be available after an ERC-20 transfer has been indexed."
      />{/if}
  </section>
</Frame>

<style>
  .all-history {
    text-align: center;
    padding: 0 1rem 1rem;
  }
</style>
