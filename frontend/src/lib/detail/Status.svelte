<script lang="ts">
  let { value }: { value: boolean | null } = $props();
</script>

<span class="explorer-status" class:success={value === true} class:failed={value === false}>
  {#if value === true}<span aria-hidden="true">✓</span> Success
  {:else if value === false}<span aria-hidden="true">×</span> Failed
  {:else}Unavailable{/if}
</span>
