<script lang="ts">
  import type { PageData } from './$types';
  import ProjectUpdate from '#lib/assets/ProjectUpdate.svelte';
  import Frame from '#lib/detail/Frame.svelte';
  import { nameOf } from '#lib/assets/format.ts';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>Update project information | PopcatScan</title></svelte:head>
<Frame title="Update project information" subtitle={nameOf(data.asset)} trail="Token profile">
  {#if data.receipt}
    <section class="explorer-card receipt">
      <h2>Request {data.receipt.status}</h2>
      {#if data.receipt.reason}<p>{data.receipt.reason}</p>{/if}
      <p>Reference <code>{data.receipt.id}</code></p>
      <a href={'/token/' + data.asset.address}>View project profile</a>
    </section>
  {:else}{#key data.asset.address}
      <ProjectUpdate
        asset={data.asset}
        profile={data.profile}
        chain={data.overview?.chainId ?? null}
        live={data.overview?.dataMode === 'live'}
      />
    {/key}{/if}
</Frame>

<style>
  .receipt {
    padding: 1.5rem;
    margin-bottom: 2rem;
  }
  .receipt h2 {
    font-size: 1.1rem;
  }
  .receipt code {
    overflow-wrap: anywhere;
  }
</style>
