<script lang="ts">
  import type { PageData } from './$types';
  import Queue from '#lib/admin/Queue.svelte';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>Report center | PopcatScan</title></svelte:head>
<Queue
  kind="reports"
  filters={data.filters}
  items={data.queue.items}
  hasMore={data.queue.hasMore}
  page={data.page}
  status={data.status}
/>
