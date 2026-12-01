<script lang="ts">
  import ReportTools from '#lib/reports/ReportTools.svelte';
  import type { PageData } from './$types';
  import Frame from '#lib/detail/Frame.svelte';
  import { afterNavigate, goto } from '$app/navigation';
  import ContractWorkspace from '#lib/detail/ContractWorkspace.svelte';
  import { contractFragmentRedirect } from '#lib/detail/contract-views.ts';
  let { data }: { data: PageData } = $props();
  function followHash() {
    const dest = contractFragmentRedirect(new URL(window.location.href), true);
    if (dest) void goto(dest, { replace: true, reset: false });
  }
  afterNavigate(followHash);
</script>

<svelte:window onhashchange={followHash} />
<svelte:head><title>{data.name} · Verified Contract | PopcatScan</title></svelte:head>
<Frame title="Contract" subtitle={data.name} trail="Verified contract">
  <ReportTools kind="contract" address={data.address} notices={data.notices} live={data.overview?.dataMode === 'live'}/>
  <ContractWorkspace address={data.address} path={'/contractsVerified/' + data.address} data={data.workspace} standalone />
</Frame>
