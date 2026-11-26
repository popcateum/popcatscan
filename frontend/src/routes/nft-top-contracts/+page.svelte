<script lang="ts">
  import type { PageData } from './$types';
  import Catalog from '#lib/assets/Catalog.svelte';
  let { data }: { data: PageData } = $props();
</script>

<Catalog kind={data.kind} result={data.result} filters={data.filters} path={data.path} />
