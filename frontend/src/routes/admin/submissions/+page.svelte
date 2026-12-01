<script lang="ts">
  import type { PageData } from './$types';
  import Queue from '#lib/admin/Queue.svelte';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>Project submissions | PopcatScan</title></svelte:head>
<Queue
  kind="submissions"
  items={data.queue.items}
  hasMore={data.queue.hasMore}
  page={data.page}
  status={data.status}
/>
