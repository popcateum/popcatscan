<script lang="ts">
  import { views } from '#lib/blockchain/views.ts';
  let { kinds, query }: { kinds: string[]; query: string } = $props();
</script>

{#if kinds.length}
  <div>
    <dt>Blockchain records</dt>
    <dd>
      {#each Object.entries(views).filter(([, v]) => kinds.includes(v.kind)) as [path, view]}
        <a href={'/' + path + '?q=' + encodeURIComponent(query)}>{view.title}</a>
      {/each}
    </dd>
  </div>
{/if}

<style>
  dd { display: flex; flex-wrap: wrap; gap: 0.35rem 1rem; }
</style>
