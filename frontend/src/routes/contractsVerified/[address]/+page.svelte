<script lang="ts">
  import type { PageData } from './$types';
  import Frame from '#lib/detail/Frame.svelte';
  import RecordNav from '#lib/detail/RecordNav.svelte';
  import VerifiedCode from '#lib/detail/VerifiedCode.svelte';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>{data.contract.name} · Verified Source | PopcatScan</title></svelte:head>
<Frame title="Contract" subtitle={data.contract.name} trail="Verified contract">
  <RecordNav
    label="Contract sections"
    items={[
      { text: 'Address', href: '/address/' + data.contract.address },
      { text: 'Code', href: '/contractsVerified/' + data.contract.address, active: true },
      { text: 'Verified Contracts', href: '/contractsVerified' },
    ]}
  />
  {#key data.contract.address}<VerifiedCode contract={data.contract} />{/key}
</Frame>
