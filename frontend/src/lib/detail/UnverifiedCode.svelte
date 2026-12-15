<script lang="ts">
  import { FileCode2 } from '@lucide/svelte';
  import type { SimilarDeployment } from './contract-views.ts';
  let { address, similar }: { address: string; similar?: SimilarDeployment | null } = $props();
</script>

<section class="explorer-card">
  <FileCode2 size={23} aria-hidden="true" />
  <div>
    {#if similar}
      <h2>{similar.matchType}</h2>
      <p>
        The creation bytecode matches
        <a href={'/contractsVerified/' + similar.address}>{similar.name} at {similar.address}</a>.
        This deployment’s constructor arguments and runtime have not been verified.
      </p>
    {:else}
      <h2>Contract source not verified</h2>
    {/if}
    <p>Submit Solidity source and compiler settings to match the deployed runtime bytecode.</p>
    <a href={'/verifyContract?address=' + address}>Verify &amp; Publish</a>
  </div>
</section>

<style>
  section {
    display: flex;
    align-items: flex-start;
    gap: 0.85rem;
    padding: 1.25rem;
  }
  h2 {
    font-size: 1rem;
    margin: 0 0 0.25rem;
  }
  p {
    color: var(--muted);
    font-size: 0.88rem;
    margin: 0 0 0.55rem;
  }
  a {
    overflow-wrap: anywhere;
    font-size: 0.88rem;
  }
</style>
