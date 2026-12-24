<script lang="ts">
  import { page } from '$app/state';
  import CopyButton from '#lib/detail/CopyButton.svelte';
  import { age, datetime, short, units } from '#lib/detail/format.ts';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import type { Column, Row } from './views';

  let {
    row,
    col,
    now,
    absolute,
    rank,
    indexed,
  }: {
    row: Row;
    col: Column;
    now: number;
    absolute: boolean;
    rank: number;
    indexed: boolean;
  } = $props();
  const value = $derived(row[col.key]);
  const raw = $derived(value == null ? '' : String(value));
  const isQuantity = $derived(/^\d+$/.test(raw));
  const isAddress = $derived(/^0x[\da-f]{40}$/i.test(raw));
  const isHash = $derived(/^0x[\da-f]{64}$/i.test(raw));
  const localParty = $derived(
    col.display === 'bridgeParty' &&
      ((col.key === 'from' && String(row.event).endsWith('Initiated')) ||
        (col.key === 'to' && String(row.event).endsWith('Finalized'))),
  );
  const seconds = $derived(/^\d+$/.test(raw) ? Number(raw) : Date.parse(raw) / 1000);

  function grouped(value: string) {
    return value.replace(/\B(?=(\d{3})+(?!\d))/g, ',');
  }
</script>

{#if col.display === 'rank'}
  {grouped(String(rank))}
{:else if value == null || raw === ''}
  <span class="explorer-muted">{col.key === 'to' && row.pool ? 'Contract creation' : '—'}</span>
{:else if col.key === 'publicKey' && row.event && /^0x[0-9a-f]{96}$/i.test(raw) && page.data.overview?.chainId === 1213}
  <a href={'https://popcornscan.popcateum.org/builders?tab=requests&q=' + raw} title={raw}>{short(raw)}</a>
  <CopyButton value={raw} label={col.label} />
{:else if col.key === 'validatorIndex' && isQuantity && (BigInt(raw) & (1n << 40n)) !== 0n}
  {@const builder = String(BigInt(raw) & ~(1n << 40n))}
  {#if page.data.overview?.chainId === 1213}
    <a href={'https://popcornscan.popcateum.org/builders?id=' + builder}>Builder #{builder}</a>
  {:else}Builder #{builder}{/if}
{:else if col.display === 'timestamp' && Number.isFinite(seconds)}
  <span title={datetime(seconds)}>{absolute ? datetime(seconds) : age(seconds, now)}</span>
{:else if col.display === 'success'}
  <span class="explorer-status" class:success={value === true} class:failed={value === false}>
    {value === true ? 'Success' : value === false ? 'Failed' : 'Unknown'}
  </span>
{:else if (col.display === 'address' || localParty) && isAddress}
  <a class="explorer-code" href={'/address/' + raw} title={raw}>{short(raw)}</a>
{:else if col.display === 'verified'}
  <a href={'/contractsVerified/' + row.address}>{raw}</a>
{:else if col.display === 'tx' && isHash && indexed}
  <a class="explorer-code" href={'/tx/' + raw} title={raw}>{short(raw)}</a>
{:else if col.display === 'canonicalHash' && isHash && indexed}
  <a class="explorer-code" href={'/block/' + raw} title={raw}>{short(raw)}</a>
{:else if col.display === 'block' && isQuantity && indexed}
  <a href={'/block/' + raw}>{grouped(raw)}</a>
{:else if col.display === 'hash' || col.display === 'tx' || col.display === 'canonicalHash' || col.display === 'bridgeParty'}
  <span class="explorer-code" title={raw}>{short(raw)}</span>
  <CopyButton value={raw} label={col.label} />
{:else if col.display === 'native' && isQuantity}
  <span title={raw + ' wei'}>{units(raw, 18)} {symbol}</span>
{:else if col.display === 'gwei' && isQuantity}
  <span title={raw + ' wei'}>{units(raw, 9)} Gwei</span>
{:else if col.display === 'depositAmount' && isQuantity}
  <span title={grouped(raw) + ' Gwei'}>{units(raw, 9)} {symbol}</span>
{:else if (col.display === 'number' || col.display === 'block') && isQuantity}
  {grouped(raw)}
{:else}
  {raw}
{/if}
