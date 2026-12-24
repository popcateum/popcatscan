<script lang="ts">
  import type { PageData } from './$types';
  import Frame from '#lib/detail/Frame.svelte';
  import Pager from '#lib/detail/Pager.svelte';
  import { short } from '#lib/detail/format.ts';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>Block Access List | PopcatScan</title></svelte:head>
<Frame title="Block Access List" trail="Block Access List">
  <section class="explorer-card">
    <div class="explorer-toolbar">
      <a href={'/block/' + data.hash}>Block {short(data.hash)}</a>
      {#if data.slot}<a href={'https://popcornscan.popcateum.org/blocks/' + data.slot}
          >Beacon slot {data.slot}</a
        >{/if}
      {#if data.result}<Pager {...data.result} path={'/block/' + data.hash + '/access-list'} />{/if}
    </div>
    {#if data.result}
      <div class="explorer-toolbar">
        {data.result.total} accounts · Verified against header <span class="explorer-code">{data.root}</span>
      </div>
      <div class="explorer-table-scroll">
        <table>
          <thead
            ><tr
              ><th>Account and RLP fields</th><th>Slots written</th><th>Slots read</th><th>Balances</th><th
                >Nonces</th
              ><th>Code changes</th></tr
            ></thead
          >
          <tbody
            >{#each data.result.items as entry}
              <tr
                ><td>
                  <a class="explorer-code" href={'/address/' + entry.address}>{entry.address}</a>
                  <details>
                    <summary>Decoded fields (hex)</summary>
                    <pre>{JSON.stringify(entry, null, 2)}</pre>
                  </details>
                </td>
                {#each [entry.writes, entry.reads, entry.balances, entry.nonces, entry.code] as field}<td
                    >{field.length}</td
                  >{/each}
              </tr>
            {/each}</tbody
          >
        </table>
      </div>
    {:else}<div class="explorer-toolbar">A verified access list is unavailable for this block.</div>{/if}
  </section>
</Frame>

<style>
  summary {
    cursor: pointer;
  }
  pre {
    max-height: 22rem;
    max-width: 36rem;
    overflow: auto;
  }
</style>
