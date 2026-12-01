<script lang="ts">
  import { LockKeyhole } from '@lucide/svelte';
  import { page } from '$app/state';
  import type { ActionData } from './$types';
  let { form }: { form: ActionData } = $props();
</script>

<svelte:head><title>Admin sign in | PopcatScan</title></svelte:head>
<section class="admin-auth adm-card">
  <span class="adm-icon"><LockKeyhole size={22} /></span>
  <h1>Administrator sign in</h1>
  <p class="adm-muted">Sign in to review submissions and manage PopcatScan.</p>
  {#if page.url.searchParams.get('created')}<p class="adm-success" role="status">
      Account created. You can sign in now.
    </p>{/if}
  <form method="POST" class="adm-form">
    <label>Login<input name="login" autocomplete="username" required maxlength="64" /></label>
    <label>
      Password<input name="password" type="password" autocomplete="current-password" required />
    </label>
    {#if form?.issue}<p class="adm-error" role="alert">{form.issue}</p>{/if}
    <button class="adm-primary">Sign in</button>
  </form>
  <a class="adm-subtle" href="/admin/setup">Use an invitation</a>
</section>
