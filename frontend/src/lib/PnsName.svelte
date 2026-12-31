<script lang="ts">
  import { page } from '$app/state';
  import { short } from './format.ts';
  let { address, mode = 'table' }: {
    address: string;
    mode?: 'table' | 'feed' | 'profile' | 'detail';
  } = $props();
  const names: Promise<Record<string, string>> | undefined = $derived(page.data.pnsNames);
</script>

{#await names}
  {#if mode === 'feed'}{short(address, 5)}{/if}
{:then labels}
  {@const name = labels?.[address.toLowerCase()]}
  {#if name}
    {@const title = 'Current primary PNS name · ' + name + ' · ' + address}
    {#if mode === 'profile'}
      <a class="profile" href={'https://pns.popcateum.org/profile/' + encodeURIComponent(name)}
        target="_blank" rel="noreferrer" {title}>PNS · {name} ↗</a>
    {:else if mode === 'detail'}
      <span class="profile" {title}>PNS · {name}</span>
    {:else if mode === 'feed'}
      <span {title}>{name} <small>{short(address, 4)}</small></span>
    {:else}
      <span class="name" {title}>{name}</span>
    {/if}
  {:else if mode === 'feed'}{short(address, 5)}{/if}
{/await}

<style>
  .name {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 10.5rem;
    font: 600 0.8rem/1.5 var(--sans, sans-serif);
    white-space: nowrap;
  }
  .profile {
    padding: 4px 9px;
    border: 1px solid var(--line);
    background: var(--tint);
    border-radius: 6px;
    overflow-wrap: anywhere;
    font-size: 0.85rem;
    font-weight: 600;
  }
  small { color: var(--muted); }
</style>
