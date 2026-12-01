<script lang="ts">
  import type { PageProps } from './$types';
  import NftDetails from '#lib/assets/NftDetails.svelte';
  let { data, form }: PageProps = $props();
</script>

<svelte:head><title>{data.item.metadata?.name || (data.item.collection ?? 'NFT') + ' #' + data.item.id} | PopcatScan</title></svelte:head>
{#key data.item.address + '/' + data.item.id}
  <NftDetails item={data.item} notices={data.notices} notice={form?.notice ?? ''} />
{/key}
