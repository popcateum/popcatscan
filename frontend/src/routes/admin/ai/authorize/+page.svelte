<script lang="ts">
  import type { PageData, ActionData } from './$types';
  let { data, form }: { data: PageData; form: ActionData } = $props();
</script>

<svelte:head><title>Authorize AI connection | PopcatScan Admin</title></svelte:head>
<div class="oauth">
  <h1>Authorize connection</h1>
  <section>
    <h2>{data.consent.name}</h2>
    <p>This application is requesting access to PopcatScan.</p>
    <h3>Requested permissions</h3>
    <ul>
      {#each data.consent.scopes as scope}<li><code>{scope}</code></li>{/each}
    </ul>
    <h3>Registered callback</h3>
    <code>{data.consent.redirectUri}</code>
    {#if form?.error}<p role="alert">{form.error}</p>{/if}
    <form method="post">
      <button class="primary" name="decision" value="approve">Authorize</button><button
        name="decision"
        value="deny"
      >
        Deny
      </button>
    </form>
  </section>
</div>

<style>
  .oauth {
    max-width: 48rem;
  }
  .oauth h1 {
    font-size: 1.3rem;
  }
  .oauth section {
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: 12px;
    padding: 24px;
  }
  .oauth h2 {
    font-size: 1.1rem;
    margin: 0;
  }
  .oauth h3 {
    font-size: 0.9rem;
    margin-bottom: 0.4rem;
  }
  .oauth code {
    overflow-wrap: anywhere;
  }
  .oauth form {
    display: flex;
    gap: 8px;
    margin-top: 20px;
  }
  .oauth button {
    border: 1px solid var(--line);
    background: var(--tint);
    color: var(--ink);
    padding: 8px 16px;
    border-radius: 7px;
    cursor: pointer;
  }
  .oauth button.primary {
    background: var(--primary);
    color: white;
  }
</style>
