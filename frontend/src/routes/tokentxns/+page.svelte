<script lang="ts">
  import type { PageData } from './$types';
  import Frame from '#lib/detail/Frame.svelte';
  import Activity from '#lib/assets/Activity.svelte';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>ERC-20 Token Transfers | PopcatScan</title></svelte:head>
<Frame title="ERC-20 Token Transfers" trail="ERC-20 Token Transfers">
  <Activity
    kind={data.kind}
    filters={data.filters}
    path={data.path}
    transfers={data.transfers}
    trades={data.trades}
    now={data.now}
  />
</Frame>
