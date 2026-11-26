<script lang="ts">
  import type { PageData } from './$types';
  import StatisticsPage from '#lib/resources/StatisticsPage.svelte';
  let { data }: { data: PageData } = $props();
</script>

<StatisticsPage stats={data.stats} selected={data.selected} mode="leaderboard" />
