<script lang="ts">
  import { onMount } from 'svelte';
  let ready = $state(false);
  onMount(() => {
    ready = true;
  });
  import type { PageData } from './$types';
  import { invalidateAll } from '$app/navigation';
  import { runAdmin as settingsAction } from '#lib/admin/client.ts';
  import { reasons } from '#lib/reports/evidence.ts';
  import '#lib/admin/settings.css';
  let { data }: { data: PageData } = $props();
  const s = $derived(data.settings),
    indexer = $derived(s.runtime.services.find((entry) => entry.service === 'indexer'));
  let busy = $state(false),
    notice = $state(''),
    failed = $state(false);
  let rpc = $state(''),
    confirmations = $state<number | undefined>(),
    poll = $state<number | undefined>(),
    start = $state<number | undefined>();
  let profiles = $state(true),
    logos = $state(true),
    reports = $state(true),
    retention = $state(90);
  let categories = $state<string[]>([]);
  $effect(() => {
    const d = s.runtime.desired;
    rpc = d.rpc;
    confirmations = d.confirmations ?? undefined;
    poll = d.pollSeconds ?? undefined;
    start = d.startBlock ?? undefined;
    reports = s.policy.reportsEnabled;
    profiles = s.policy.profilesEnabled;
    logos = s.policy.logosEnabled;
    retention = s.policy.retentionDays;
    categories = [...s.policy.reportCategories];
  });
  async function run(name: string, args: Record<string, unknown>) {
    if (busy) return;
    busy = true;
    failed = false;
    notice = '';
    try {
      const v = await settingsAction(name, args);
      if (name === 'test_rpc')
        notice =
          'Connection verified at block ' +
          Number(v.height).toLocaleString() +
          ' on chain ' +
          v.chainId +
          '.';
      else {
        await invalidateAll();
        notice = 'Revision ' + v.revision + ' saved.';
      }
    } catch (e) {
      notice = e instanceof Error ? e.message : 'Request failed.';
      failed = true;
    } finally {
      busy = false;
    }
  }
</script>

<svelte:head><title>Operational settings | PopcatScan Admin</title></svelte:head>
<div class="settings-stack" inert={!ready}>
  <h1 class="settings-heading">Operational settings</h1>
  {#if notice}<div class:error={failed} class="settings-msg" role="status">{notice}</div>{/if}
  <section class="settings-box">
    <h2>Chain and indexer</h2>
    <div class="settings-grid">
      <div><small class="settings-muted">Chain ID</small><br />{s.runtime.chainId}</div>
      <div>
        <small class="settings-muted">RPC height</small><br
        />{s.runtime.rpcHeight?.toLocaleString() ?? 'Unavailable'}
      </div>
      <div>
        <small class="settings-muted">Indexed height</small><br
        />{s.runtime.indexed.height?.toLocaleString() ?? 'Unavailable'}
      </div>
      <div>
        <small class="settings-muted">Historical blocks remaining</small><br
        />{s.runtime.indexed.remaining?.toLocaleString() ?? 'Unavailable'}
      </div>
    </div>
    <p class="settings-hint">Genesis <code>{s.runtime.indexed.genesis ?? 'Not indexed'}</code></p>
    <form
      onsubmit={(event) => {
        event.preventDefault();
        void run('update_indexer', {
          expectedRevision: s.runtime.desired.revision,
          rpc,
          confirmations: confirmations ?? null,
          pollSeconds: poll ?? null,
          startBlock: start ?? null,
        });
      }}
    >
      <div class="settings-grid">
        <label class="field">
          RPC endpoint<select required bind:value={rpc}>
            {#each s.rpcCandidates as name}<option value={name}>{name}</option>{/each}
          </select>
        </label>
        <label class="field">
          Confirmations<input
            type="number"
            min="0"
            max="65535"
            step="1"
            bind:value={confirmations}
            placeholder={'Environment · ' + (indexer?.confirmations ?? 'default')}
          />
        </label>
        <label class="field">
          Poll interval (seconds)<input
            type="number"
            min="1"
            max="3600"
            step="1"
            bind:value={poll}
            placeholder={'Environment · ' + (indexer?.pollSeconds ?? 'default')}
          />
        </label>
        <label class="field">
          Historical start block<input
            type="number"
            min="0"
            max={s.runtime.rpcHeight ?? undefined}
            step="1"
            bind:value={start}
            placeholder={'Environment · ' + (indexer?.startBlock ?? 'automatic')}
          />
        </label>
      </div>
      <p class="settings-hint">
        Empty fields use the deployment values. Lowering the historical start extends collection.
        Each process verifies the chain identity before switching RPC.
      </p>
      <div class="settings-actions">
        <button
          type="submit"
          class="settings-save"
          disabled={busy || !rpc || !s.rpcCandidates.length}
        >
          Apply settings
        </button><button
          type="button"
          class="settings-secondary"
          disabled={busy || !rpc || !s.rpcCandidates.length}
          onclick={() => run('test_rpc', { rpc })}
        >
          Test connection
        </button>
      </div>
    </form>
  </section>
  <section class="settings-box">
    <div class="settings-row">
      <h2>Applied configuration</h2>
      <button class="settings-secondary" onclick={() => invalidateAll()}>Refresh</button>
    </div>
    <p class="settings-hint">Requested revision {s.runtime.desired.revision}</p>
    <div class="settings-scroll">
      <table class="settings-table">
        <thead>
          <tr>
            <th>Service</th><th>Revision</th><th>RPC</th><th>Confirmations</th><th>
              Poll interval
            </th><th>Last seen</th>
          </tr>
        </thead><tbody>
          {#each s.runtime.services as item}<tr>
              <td>{item.service}</td><td>
                {item.revision} · {item.error
                  ? 'Failed'
                  : !item.online
                    ? 'Offline'
                    : item.revision === s.runtime.desired.revision
                      ? 'Applied'
                      : 'Pending'}
              </td><td>{item.rpc}</td><td>{item.confirmations ?? '—'}</td><td>
                {item.pollSeconds != null ? item.pollSeconds + ' s' : '—'}
              </td><td>{new Date(item.lastSeen).toISOString()}</td>
            </tr>{#if item.error}<tr><td colspan="6">{item.error}</td></tr>{/if}{:else}<tr>
              <td colspan="6">Waiting for a live service to report its configuration.</td>
            </tr>{/each}
        </tbody>
      </table>
    </div>
    <p class="settings-hint">Public origin · {s.origin ?? 'Not configured'}</p>
  </section>
  <section class="settings-box">
    <h2>Intake policy</h2>
    <form
      onsubmit={(event) => {
        event.preventDefault();
        void run('update_policy', {
          expectedRevision: s.policy.revision,
          reportsEnabled: reports,
          profilesEnabled: profiles,
          logosEnabled: logos,
          retentionDays: retention,
          reportCategories: categories,
        });
      }}
    >
      <label class="settings-check">
        <input type="checkbox" bind:checked={reports} /> Accept new reports
      </label>
      <label class="settings-check">
        <input type="checkbox" bind:checked={profiles} /> Accept project information submissions
      </label>
      <label class="settings-check">
        <input type="checkbox" bind:checked={logos} /> Accept logo replacements in project submissions
      </label>
      <fieldset class="reason-options">
        <legend>Accepted report reasons</legend>{#each reasons as r}<label class="settings-check">
            <input type="checkbox" bind:group={categories} value={r[0]} />{r[1]}
          </label>{/each}
      </fieldset>
      <label class="field">
        Retain private report evidence after closure (days)<input
          type="number"
          min="1"
          max="730"
          required
          bind:value={retention}
        />
      </label>
      <div class="settings-actions">
        <button class="settings-save" disabled={busy || !categories.length}>Save policy</button>
      </div>
    </form>
  </section>
  <section class="settings-box">
    <h2>Recent settings changes</h2>
    {#each s.history as entry}
      <details>
        <summary>
          {entry.operation.replaceAll('_', ' ')} · {entry.actor} · {new Date(
            entry.at,
          ).toISOString()}
        </summary>
        <div class="settings-scroll">
          <table class="settings-table">
            <thead><tr><th>Field</th><th>Before</th><th>After</th></tr></thead><tbody>
              {#each Object.keys(entry.published).filter((k) => k !== 'revision' && JSON.stringify(entry.published[k]) !== JSON.stringify(entry.previous[k])) as key}
                <tr>
                  <td>{key.replaceAll('_', ' ')}</td><td>
                    {String(entry.previous[key] ?? 'Default')}
                  </td><td>{String(entry.published[key] ?? 'Default')}</td>
                </tr>{:else}<tr><td colspan="3">Same values published.</td></tr>{/each}
            </tbody>
          </table>
        </div>
      </details>{:else}<p class="settings-muted">No changes recorded yet.</p>{/each}
  </section>
</div>

<style>
  code {
    overflow-wrap: anywhere;
  }
  .reason-options {
    border: 1px solid var(--line);
    border-radius: 8px;
    margin: 1rem 0;
  }
  .settings-box details {
    padding: 0.6rem 0;
    border-top: 1px solid var(--line);
  }
  summary {
    cursor: pointer;
    overflow-wrap: anywhere;
  }
  .settings-table td {
    overflow-wrap: anywhere;
  }
</style>
