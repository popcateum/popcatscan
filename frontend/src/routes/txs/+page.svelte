<script lang="ts">
  import type { PageData } from './$types';
  import ListStats from '#lib/detail/ListStats.svelte';
  import Frame from '#lib/detail/Frame.svelte';
  import TransactionTable from '#lib/detail/TransactionTable.svelte';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>Transactions | PopcatScan</title></svelte:head>
<Frame title="Transactions" trail="Transactions">
  <ListStats
    summary={data.summary}
    mode="transactions"
    gasPrice={data.overview?.gasPriceGwei ?? null}
  />
  <TransactionTable listing result={data.result} path="/txs" now={data.now} heading="" />
</Frame>
