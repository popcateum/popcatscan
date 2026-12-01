<script lang="ts">
  import type { PageData } from './$types';
  import { invalidateAll } from '$app/navigation';
  import { runAdmin, label, formatDate } from '#lib/admin/client.ts';
  let { data }: { data: PageData } = $props();
  let role = $state('reviewer'),
    invite = $state(''),
    issue = $state(''),
    busy = $state(false);
  async function run(op: string, args: unknown) {
    busy = true;
    issue = '';
    try {
      const r = await runAdmin(op, args);
      if (r.invitation) invite = new URL('/admin/setup#' + r.invitation, location.origin).href;
      await invalidateAll();
    } catch (e) {
      issue = (e as Error).message;
    } finally {
      busy = false;
    }
  }
</script>

<svelte:head><title>Administrators | PopcatScan</title></svelte:head>
<div class="adm-page-head"><h1>Administrators</h1></div>
<div class="adm-stack">
  <section class="adm-card">
    <h2>Invite an administrator</h2>
    <form
      class="adm-controls"
      onsubmit={(e) => {
        e.preventDefault();
        run('invite_admin', { role });
      }}
    >
      <label for="invite-role">Role</label><select id="invite-role" bind:value={role}>
        <option value="viewer">Viewer</option><option value="reviewer">Reviewer</option><option
          value="owner"
        >
          Owner
        </option>
      </select>
      <button disabled={busy} class="adm-primary">Create invitation</button>
    </form>
    {#if invite}<p class="adm-muted">
        Share this single-use link privately. It expires in 30 minutes.
      </p>
      <input aria-label="Invitation link" class="adm-input" readonly value={invite} />{/if}
    {#if issue}<p class="adm-error" role="alert">{issue}</p>{/if}
  </section>
  <section class="adm-card">
    <h2>Accounts</h2>
    <div class="adm-table-wrap">
      <table class="adm-table">
        <thead>
          <tr><th>Login</th><th>Role</th><th>Status</th><th>Created</th><th></th></tr>
        </thead><tbody>
          {#each data.accounts.items as u}<tr>
              <td>{u.login}</td><td>{label(u.role)}</td><td>
                <span class="adm-badge">{u.enabled ? 'Active' : 'Disabled'}</span>
              </td><td>{formatDate(u.createdAt)}</td><td>
                {#if u.id !== data.staff?.id}<button
                    class="adm-button"
                    disabled={busy}
                    onclick={() =>
                      run('set_admin_enabled', { login: u.login, enabled: !u.enabled })}
                  >
                    {u.enabled ? 'Disable' : 'Enable'}
                  </button>{/if}
              </td>
            </tr>{/each}
        </tbody>
      </table>
    </div>
  </section>
</div>
