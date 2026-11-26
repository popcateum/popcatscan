<script lang="ts">
  import HelpTooltip from './HelpTooltip.svelte';
  let { name, help }: { name: string; help: string } = $props();
</script>

<span class="field-label">
  <HelpTooltip {name} {help} />
  <span>{name}</span>
</span>

<style>
  .field-label {
    display: inline-flex;
    align-items: center;
    gap: 0.38rem;
  }
</style>
