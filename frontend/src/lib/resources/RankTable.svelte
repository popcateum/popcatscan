<script lang="ts">
  import type { Board, Ranking } from './data';
  import { count, short } from '#lib/format.ts';
  import { units } from '#lib/detail/format.ts';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  let {
    board,
    rows,
    compact = false,
  }: { board: Board; rows: Ranking[]; compact?: boolean } = $props();
</script>

<div class="scroll">
  <table>
    <thead>
      <tr>
        <th>Rank</th><th>{board.key === 'contracts' ? 'Token contract' : 'Address'}</th><th>
          {board.countLabel}
        </th>{#if !compact}<th>{board.valueLabel}</th>{/if}
      </tr>
    </thead>
    <tbody>
      {#each rows as r, i (r.address)}
        <tr>
          <td class="rank">{i + 1}</td><td>
            <a
              href={(board.key === 'contracts' ? '/token/' : '/address/') + r.address}
              title={r.address}
            >
              {short(r.address, compact ? 5 : 10)}
            </a>
          </td>
          <td>{count(r.count)}</td>
          {#if !compact}<td>
              {board.key === 'producers'
                ? BigInt(r.value).toLocaleString('en-US')
                : units(r.value, 18, 8) + ' ' + symbol}
            </td>{/if}
        </tr>
      {:else}<tr>
          <td class="empty-row" colspan={compact ? 3 : 4}>No indexed activity in this period.</td>
        </tr>{/each}
    </tbody>
  </table>
</div>
