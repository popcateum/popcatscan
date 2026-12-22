<script lang="ts">
  import { page } from '$app/state';
  import { SearchX, ServerOff } from '@lucide/svelte';
  import Search from '#lib/Search.svelte';
</script>

<svelte:head><title>{page.status} | PopcatScan</title></svelte:head>
<div class="container error">
  <div class="panel">
    <div class="icon">
      {#if page.status >= 500}<ServerOff size={27} />{:else}<SearchX size={27} />{/if}
    </div>
    <small>HTTP {page.status}</small>
    <h1>
      {page.status >= 500
        ? 'Explorer unavailable'
        : page.status === 400
          ? 'Invalid request'
          : 'Record not found'}
    </h1>
    <p>{page.error?.message || 'This record could not be found in the local index.'}</p>
    <Search /><a href="/">Return to explorer home</a>
  </div>
</div>

<style>
  .error {
    padding: 70px 0;
    max-width: 700px;
  }
  .panel {
    padding: 38px;
  }
  .icon {
    display: inline-grid;
    place-items: center;
    width: 49px;
    height: 49px;
    border-radius: var(--control-radius, 10px);
    background: var(--accent-tint);
    color: var(--blue);
    margin-bottom: 17px;
  }
  small {
    display: block;
    color: var(--muted);
  }
  h1 {
    font-size: 1.7rem;
  }
  p {
    color: var(--muted);
    margin: 8px 0 22px;
  }
  a {
    display: inline-block;
    margin-top: 18px;
  }
  :global(:where([data-design='popcateum'])) {
    .panel {
      padding: clamp(1.25rem, 4vw, 2.375rem);
    }
    .icon {
      border: 1px solid var(--navy);
      box-shadow: 2px 2px var(--navy);
      background: var(--butter);
      color: var(--navy);
    }
    h1 {
      font-size: clamp(1rem, 3.5vw, 1.4rem);
    }
  }
</style>
