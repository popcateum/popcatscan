<script lang="ts">
  import { onMount } from 'svelte';
  import { replaceState } from '$app/navigation';
  import { page } from '$app/state';
  import { UserRoundPlus } from '@lucide/svelte';
  import type { ActionData } from './$types';
  let { form }: { form: ActionData } = $props();
  let invitation = $state('');
  onMount(() => {
    if (location.hash) {
      invitation = location.hash.slice(1);
      replaceState(location.pathname + location.search, page.state);
    }
  });
</script>

<svelte:head><title>Administrator setup | PopcatScan</title></svelte:head>
<section class="admin-auth adm-card">
  <span class="adm-icon"><UserRoundPlus size={22} /></span>
  <h1>Set up your account</h1>
  <p class="adm-muted">
    Use the invitation from your PopcatScan owner or the server bootstrap command.
  </p>
  <form method="POST" class="adm-form">
    <label>
      Invitation code<input name="invitation" bind:value={invitation} autocomplete="off" required />
    </label>
    <label>
      Login<input name="login" minlength="2" maxlength="64" required autocomplete="username" />
    </label>
    <label>
      Password<input
        type="password"
        name="password"
        minlength="12"
        maxlength="256"
        placeholder="At least 12 characters"
        required
        autocomplete="new-password"
      />
    </label>
    {#if form?.issue}<p class="adm-error" role="alert">{form.issue}</p>{/if}
    <button class="adm-primary" disabled={!invitation.trim()}>Create account</button>
  </form>
  <a class="adm-subtle" href="/admin/login">Back to sign in</a>
</section>
