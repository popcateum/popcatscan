<script lang="ts">
  import type { NativeTransfer, PageResult } from '#lib/types.ts';
  import PnsName from '../PnsName.svelte';
  import { num, short, units } from './format.ts';
  import { currencySymbol } from '#lib/network.ts';
  let { result }: { result: PageResult<NativeTransfer> } = $props();
</script>

<div class="explorer-table-scroll">
  <table>
    <thead
      ><tr
        ><th>Block</th><th>Transaction</th><th>Log</th><th>From</th><th>To</th><th class="explorer-right"
          >Amount ({currencySymbol()})</th
        ></tr
      ></thead
    >
    <tbody>
      {#each result.items as e (e.hash + ':' + e.logIndex)}
        <tr>
          <td><a href={'/block/' + e.blockNumber}>{num(e.blockNumber)}</a></td>
          <td><a class="explorer-code" title={e.hash} href={'/tx/' + e.hash}>{short(e.hash)}</a></td>
          <td>{e.logIndex}</td>
          {#each [e.from, e.to] as a}
            <td><a class="explorer-code" title={a} href={'/address/' + a}><PnsName address={a} />{short(a)}</a></td>
          {/each}
          <td class="explorer-right">{units(e.amount, 18)}</td>
        </tr>
      {:else}
        <tr><td colspan="6">No indexed native transfer logs.</td></tr>
      {/each}
    </tbody>
  </table>
</div>
