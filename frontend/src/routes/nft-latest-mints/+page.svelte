<script lang="ts">
  import type { PageData } from './$types';
  import Frame from '#lib/detail/Frame.svelte';
  import Activity from '#lib/assets/Activity.svelte';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>Latest NFT Mints | PopcatScan</title></svelte:head>
<Frame title="Latest NFT Mints" trail="Latest NFT Mints">
  <Activity
    kind={data.kind}
    filters={data.filters}
    path={data.path}
    transfers={data.transfers}
    trades={data.trades}
    now={data.now}
  />
</Frame>
