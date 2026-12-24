<script lang="ts">
  import type { PageData } from './$types';
  import Frame from '#lib/detail/Frame.svelte';
  import NativeTransfers from '#lib/detail/NativeTransfers.svelte';
  import Pager from '#lib/detail/Pager.svelte';
  import { currencySymbol } from '#lib/network.ts';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>Native Transfers | PopcatScan</title></svelte:head>
<Frame title={'Native ' + currencySymbol() + ' Transfers'} trail="Native Transfers">
  <section class="explorer-card">
    <div class="explorer-toolbar">
      <span>Protocol logs since Amsterdam, including value moved by contracts.</span>
      {#if data.filter}<a href="/native-transfers">Clear filters</a>{/if}
      <Pager {...data.result} path={data.path} />
    </div>
    <NativeTransfers result={data.result} />
  </section>
</Frame>
