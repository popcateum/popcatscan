<script lang="ts">
  import type { PageData } from './$types';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import Results from '#lib/more/services/Results.svelte';
  import { age, short } from '#lib/format.ts';
  import { datetime } from '#lib/detail/format.ts';
  import { assetUnits } from '#lib/assets/format.ts';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  let { data }: { data: PageData } = $props();
  const fields = [
    ['from', 'From address', 'text', '0x…'],
    ['to', 'To address', 'text', '0x…'],
    ['token', 'Token contract', 'text', '0x…'],
    ['method', 'Method ID', 'text', '0x12345678'],
    ['minBlock', 'From block', 'number', '0'],
    ['maxBlock', 'To block', 'number', 'Latest block'],
    ['after', 'Start date (UTC)', 'date', ''],
    ['before', 'End date (UTC)', 'date', ''],
    ['min', 'Minimum amount', 'text', '0'],
    ['max', 'Maximum amount', 'text', 'Any amount'],
  ];
</script>

<ToolFrame
  title="Advanced Filter"
  description="Filter indexed transactions, internal calls and token transfers."
  sidebar={false}
>
  <form class="more-card service-form" method="GET">
    <div class="service-fields">
      <label class="more-field">
        Transaction type<select name="kind" value={data.params.kind ?? 'all'}>
          {#each [['all', 'All types'], ['transaction', 'Transactions'], ['internal', 'Internal transactions'], ['ERC-20', 'ERC-20 transfers'], ['ERC-721', 'ERC-721 transfers'], ['ERC-1155', 'ERC-1155 transfers']] as [v, l]}<option
              value={v}
            >
              {l}
            </option>{/each}
        </select>
      </label>
      <label class="more-field">
        Status<select name="status" value={data.params.status ?? ''}>
          <option value="">All statuses</option><option value="success">Success</option><option
            value="failed"
          >
            Failed
          </option>
        </select>
      </label>
      {#each fields as [name, label, type, placeholder]}<label class="more-field">
          {label}<input
            {type}
            {name}
            {placeholder}
            value={data.params[name] ?? ''}
            min={type === 'number' ? 0 : undefined}
          />
        </label>{/each}
    </div>
    <div class="service-actions service-controls">
      <button class="more-button">Apply Filter</button><a
        class="more-button secondary"
        href="/advanced-filter"
      >
        Reset
      </a>
    </div>
  </form>
  {#if data.error}<p class="more-error" role="alert">{data.error}</p>{/if}
  {#if data.result}<Results
      columns={[
        'Transaction Hash',
        'Type',
        'Method',
        'Block',
        'Age',
        'From',
        'To',
        'Amount',
        'Asset',
        'Status',
      ]}
      result={data.result}
      path={data.path}
    >
      {#each data.result.items as r}
        <tr>
          <td><a class="service-code" href={'/tx/' + r.hash} title={r.hash}>{short(r.hash)}</a></td>
          <td><span class="service-chip">{r.kind}</span></td><td class="service-code">
            {r.method === '0x' ? 'Transfer' : (r.method ?? '—')}
          </td>
          <td><a href={'/block/' + r.block}>{r.block}</a></td><td title={datetime(r.timestamp)}>
            {age(r.timestamp, data.now)}
          </td>
          <td>
            <a class="service-code" href={'/address/' + r.from} title={r.from}>{short(r.from)}</a>
          </td>
          <td>
            {#if r.to}<a class="service-code" href={'/address/' + r.to} title={r.to}>
                {short(r.to)}
              </a>{:else}Contract creation{/if}
          </td>
          <td>
            {r.decimals === null ? r.amount + ' base units' : assetUnits(r.amount, r.decimals)}
          </td>
          <td>
            {#if r.token}<a href={'/token/' + r.token}>
                {r.symbol ?? short(r.token)}{r.tokenId !== null ? ' #' + r.tokenId : ''}
              </a>{:else}{symbol}{/if}
          </td>
          <td>{r.status === null ? 'Unknown' : r.status ? 'Success' : 'Failed'}</td>
        </tr>
      {/each}
    </Results>{/if}
</ToolFrame>
