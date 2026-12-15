<script lang="ts">
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import ContractInteraction from './ContractInteraction.svelte';
  import RecordNav from './RecordNav.svelte';
  import VerifiedCode from './VerifiedCode.svelte';
  import ImplementationInfo from './ImplementationInfo.svelte';
  import UnverifiedCode from './UnverifiedCode.svelte';
  import {
    asProxy, contractViews, contractViewUrl,
    type ContractView, type ContractWorkspaceData,
  } from './contract-views.ts';

  let { address, path, data, standalone = false }: {
    address: string; path: string; data: ContractWorkspaceData; standalone?: boolean;
  } = $props();
  const views = $derived((Object.keys(contractViews) as ContractView[]).filter(view =>
    view === 'code' || view === data.view || (asProxy(view) ? data.implementation?.verified : data.verifiedName)
  ));
  const navigation = $derived([
    ...(standalone ? [{ text: 'Address', href: '/address/' + address }] : []),
    ...views.map(view => ({
      text: contractViews[view], href: contractViewUrl(path, view, standalone), active: view === data.view,
    })),
    ...(standalone ? [{ text: 'Verified Contracts', href: '/contractsVerified' }] : []),
  ]);
</script>

<section class="contract-workspace" aria-label="Contract" id={data.view}>
  {#if data.implementation}<ImplementationInfo implementation={data.implementation} />{/if}
  {#if navigation.length > 1}
    <RecordNav label="Contract tools" items={navigation} />
  {/if}
  {#if data.view === 'code'}
    {#if data.contract}
      {#key data.contract.address}<VerifiedCode contract={data.contract} />{/key}
    {:else}
      <UnverifiedCode {address} similar={data.similar} />
    {/if}
  {:else if data.interaction}
    {@const iface = data.interaction}
    {#key [address, iface.abiAddress, iface.codeHash, iface.genesisHash, data.view].join(':')}
      <ContractInteraction {address} abi={iface.abi} abiAddress={iface.abiAddress} codeHash={iface.codeHash}
        genesisHash={iface.genesisHash} chainId={iface.chainId} proxy={asProxy(data.view)} {symbol}
        mode={data.view === 'readContract' || data.view === 'readProxyContract' ? 'read' : 'write'} />
    {/key}
  {:else}
    <div class="explorer-card unavailable" role="status">
      <h2>{contractViews[data.view]}</h2>
      <p>{data.interfaceError ?? 'The verified contract interface is unavailable.'}</p>
      <a href={contractViewUrl(path, 'code', standalone)}>View contract source</a>
    </div>
  {/if}
</section>
<style>
  .contract-workspace {scroll-margin-top:6.5rem;min-width:0}
  .unavailable {padding:1.2rem;font-size:.875rem}
  h2 {font-size:1rem;margin:0}
  p {color:var(--muted);margin:.45rem 0}
</style>
