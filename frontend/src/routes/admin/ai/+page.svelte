<script lang="ts">
  import { invalidateAll } from '$app/navigation';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  const model = $derived(data.operations),
    categories = [
      'impersonation',
      'phishing',
      'misleading',
      'abuse',
      'copyright',
      'privacy',
      'suspicious_activity',
      'other',
    ];
  let name = $state(''),
    callback = $state(''),
    days = $state(30),
    limit = $state(20),
    scopes = $state<string[]>(['monitor:read']),
    actions = $state<string[]>([]),
    reasons = $state<string[]>([]);
  let editing = $state(''),
    editingVersion = $state(0),
    lifetime = $state(24);
  let notice = $state(''),
    secret = $state(''),
    pending = $state(false),
    failed = $state(false),
    expanded = $state(''),
    globalConfirm = $state(false);
  const labels: Record<string, string> = {
    'monitor:read': 'Read operational status',
    'reports:read': 'Read reports',
    'reports:triage': 'Claim reports and add notes',
    'reports:propose': 'Propose report actions',
    'reports:apply': 'Apply temporary report restrictions',
    'profiles:read': 'Read profile applications',
    'profiles:propose': 'Propose profile decisions',
    'profiles:decide': 'Approve or reject profiles',
    'settings:read': 'Read settings',
    'settings:test': 'Test configured RPC endpoints',
    'settings:propose': 'Propose settings changes',
  };
  function toggleScope(s: string, on: boolean) {
    const dependencies: Record<string, string[]> = {
      'reports:triage': ['reports:read'],
      'reports:propose': ['reports:triage', 'reports:read'],
      'reports:apply': ['reports:triage', 'reports:read'],
      'profiles:propose': ['profiles:read'],
      'profiles:decide': ['profiles:read'],
      'settings:test': ['settings:read'],
      'settings:propose': ['settings:read'],
    };
    scopes = on
      ? [...new Set([...scopes, s, ...(dependencies[s] || [])])]
      : scopes.filter((v) => v !== s && !dependencies[v]?.includes(s));
  }
  async function run(operation: string, args: Record<string, unknown> = {}) {
    if (pending) return null;
    pending = true;
    notice = '';
    secret = '';
    failed = false;
    try {
      const res = await fetch('/admin/op/mcp_manage_' + operation, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(args),
      });
      const result = await res.json();
      if (!res.ok) throw Error(result.error || 'The change failed.');
      if (result.token) secret = result.token;
      await invalidateAll();
      notice = operation === 'token' ? 'Copy this token now. It is shown once.' : 'Changes saved.';
      return result;
    } catch (e) {
      failed = true;
      notice = e instanceof Error ? e.message : 'Request failed.';
      return null;
    } finally {
      pending = false;
    }
  }
  function edit(c?: PageData['operations']['connections'][number]) {
    editing = c?.id || '';
    editingVersion = c?.version || 0;
    name = c?.name || '';
    callback = c?.redirectUri || '';
    scopes = [...(c?.scopes || ['monitor:read'])];
    limit = c?.dailyLimit ?? 20;
    days = c
      ? Math.max(1, Math.min(365, Math.ceil((Date.parse(c.expiresAt) - Date.now()) / 86400000)))
      : 30;
    actions = [...(c?.reportActions || [])];
    reasons = [...(c?.reportCategories || [])];
    if (c) document.querySelector('#ai-connection-name')?.scrollIntoView({ block: 'center' });
  }
  async function create(ev: SubmitEvent) {
    ev.preventDefault();
    const result = await run(editing ? 'update' : 'create', {
      ...(editing ? { id: editing, expected_version: editingVersion } : {}),
      name,
      redirect_uri: callback,
      days,
      daily_limit: limit,
      scopes,
      report_actions: actions,
      report_categories: reasons,
    });
    if (result) {
      if (editing) notice = 'Connection updated. Issue a new token or authorize again.';
      edit();
      expanded = result.id;
    }
  }
  const date = (s: string | null) => (s ? new Date(s).toLocaleString() : '—');
</script>

<svelte:head><title>AI connections | PopcatScan Admin</title></svelte:head>
<div class="ai">
  <header>
    <h1>AI connections</h1>
    <span class:off={!model.enabled}>{model.enabled ? 'Enabled' : 'Paused'}</span>
  </header>
  {#if notice}<div role="status" class="notice" class:failed>
      {notice}
      {#if secret}<div class="credential">
          <input
            aria-label="New access token"
            readonly
            value={secret}
            onclick={(e) => e.currentTarget.select()}
          /><button
            onclick={() => {
              secret = '';
              notice = 'Token hidden.';
            }}
          >
            Hide
          </button>
        </div>{/if}
    </div>{/if}
  <section>
    <div class="heading">
      <div>
        <h2>MCP endpoint</h2>
        <code>{model.endpoint}</code>
      </div>
      {#if globalConfirm}<div class="inline">
          <button
            class="danger"
            disabled={pending}
            onclick={async () => {
              await run('global', { enabled: false });
              globalConfirm = false;
            }}
          >
            Pause and revoke all tokens
          </button><button onclick={() => (globalConfirm = false)}>Cancel</button>
        </div>
      {:else}<button
          disabled={pending}
          onclick={() =>
            model.enabled ? (globalConfirm = true) : run('global', { enabled: true })}
        >
          {model.enabled ? 'Pause all connections' : 'Enable connections'}
        </button>{/if}
    </div>
  </section>
  <section>
    <h2>{editing ? 'Edit connection' : 'New connection'}</h2>
    <form onsubmit={create}>
      <div class="fields">
        <label>
          Name<input
            id="ai-connection-name"
            required
            maxlength="100"
            bind:value={name}
            placeholder="Image review assistant"
          />
        </label><label>
          OAuth callback URL <small>Optional for Bearer tokens</small><input
            type="url"
            maxlength="2048"
            bind:value={callback}
            placeholder="https://client.example/callback"
          />
        </label>
        <label>
          Expires in days<input type="number" required min="1" max="365" bind:value={days} />
        </label><label>
          Daily change limit<input type="number" required min="0" max="1000" bind:value={limit} />
        </label>
      </div>
      <fieldset>
        <legend>Permissions</legend>
        <div class="checks">
          {#each model.availableScopes as s}<label>
              <input
                type="checkbox"
                checked={scopes.includes(s)}
                onchange={(e) => toggleScope(s, e.currentTarget.checked)}
              />{labels[s] || s}
            </label>{/each}
        </div>
      </fieldset>
      {#if scopes.includes('reports:apply')}<fieldset>
          <legend>Allowed temporary actions</legend>
          <div class="checks">
            {#each ['warn', 'hide_image', 'hide_link'] as a}<label>
                <input type="checkbox" bind:group={actions} value={a} />{a.replaceAll('_', ' ')}
              </label>{/each}
          </div>
        </fieldset>
        <fieldset>
          <legend>Allowed report categories</legend>
          <div class="checks">
            {#each categories as c}<label>
                <input type="checkbox" bind:group={reasons} value={c} />{c.replaceAll('_', ' ')}
              </label>{/each}
          </div>
        </fieldset>{/if}
      <div class="inline">
        <button class="primary" disabled={pending || !scopes.length}>
          {editing ? 'Save and revoke existing tokens' : 'Create connection'}
        </button>{#if editing}<button type="button" onclick={() => edit()}>Cancel edit</button>{/if}
      </div>
    </form>
  </section>
  <section>
    <h2>Registered connections</h2>
    {#each model.connections as c}<article>
        <div class="heading">
          <div>
            <b>{c.name}</b> <span class:off={!c.enabled}>{c.enabled ? 'Enabled' : 'Paused'}</span>
            <p>Last used {date(c.lastUsedAt)} · Expires {date(c.expiresAt)}</p>
          </div>
          <button
            aria-expanded={expanded === c.id}
            onclick={() => (expanded = expanded === c.id ? '' : c.id)}
          >
            {expanded === c.id ? 'Close' : 'Manage'}
          </button>
        </div>
        {#if expanded === c.id}<dl>
            <dt>Client ID</dt>
            <dd><code>{c.id}</code></dd>
            <dt>Permissions</dt>
            <dd>{c.scopes.join(', ')}</dd>
            <dt>Daily change limit</dt>
            <dd>{c.dailyLimit}</dd>
            {#if c.redirectUri}<dt>OAuth callback</dt>
              <dd>{c.redirectUri}</dd>{/if}
            {#if c.reportActions.length}<dt>Direct action policy</dt>
              <dd>{c.reportActions.join(', ')} · {c.reportCategories.join(', ')}</dd>{/if}
          </dl>
          <div class="inline">
            <button onclick={() => edit(c)}>Edit connection</button>
            <label>
              Token lifetime<select bind:value={lifetime}>
                <option value={24}>24 hours</option><option value={720}>30 days</option><option
                  value={2160}
                >
                  90 days
                </option>
              </select>
            </label>
            <button
              class="primary"
              disabled={pending ||
                !model.enabled ||
                !c.enabled ||
                Date.parse(c.expiresAt) <= Date.now()}
              onclick={() => run('token', { id: c.id, hours: lifetime })}
            >
              Issue access token
            </button>
            <button
              disabled={pending}
              onclick={() => run(c.enabled ? 'pause' : 'resume', { id: c.id })}
            >
              {c.enabled ? 'Pause and revoke tokens' : 'Resume connection'}
            </button>
          </div>
          {#each c.tokens as t}<div class="token">
              <div>
                {t.oauth ? 'OAuth grant' : 'Bearer token'} <code>{t.id.slice(0, 8)}</code><small>
                  Expires {date(t.expiresAt)}
                </small>
              </div>
              <button
                class="danger"
                disabled={pending}
                onclick={() => run('revoke_token', { id: c.id, token_id: t.id })}
              >
                Revoke
              </button>
            </div>{/each}
        {/if}
      </article>{:else}<p>No connections registered.</p>{/each}
  </section>
  <section>
    <h2>Recent tool calls</h2>
    {#if model.recent.length}<div class="scroll">
        <table>
          <thead>
            <tr><th>Time</th><th>Connection</th><th>Tool</th><th>Result</th></tr>
          </thead><tbody>
            {#each model.recent as row}<tr>
                <td>{date(row.at)}</td><td>{row.name}</td><td><code>{row.tool}</code></td><td>
                  {row.status}
                </td>
              </tr>{/each}
          </tbody>
        </table>
      </div>{:else}<p>No tool calls yet.</p>{/if}
  </section>
</div>

<style>
  .ai {
    display: grid;
    gap: 16px;
    min-width: 0;
  }
  .ai header,
  .heading,
  .inline,
  .credential,
  .token {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .ai h1 {
    font-size: 1.3rem;
    margin: 0;
  }
  .ai h2 {
    font-size: 1rem;
    margin: 0 0 12px;
  }
  .ai p,
  .ai small,
  .ai dt {
    font-size: 0.8rem;
    color: var(--muted);
  }
  .ai p {
    margin: 0.4rem 0;
  }
  .ai section {
    background: var(--card);
    border: 1px solid var(--line);
    padding: 18px;
    border-radius: 0.75rem;
    min-width: 0;
  }
  .ai article {
    border-top: 1px solid var(--line);
    padding-block: 14px;
  }
  .ai span {
    font-size: 0.73rem;
    color: #008574;
    background: color-mix(in srgb, #008574 10%, transparent);
    border-radius: 5px;
    padding: 3px 8px;
  }
  .ai span.off {
    background: var(--tint);
    color: var(--muted);
  }
  .ai form,
  .ai label {
    display: grid;
    gap: 7px;
  }
  .ai form {
    gap: 16px;
  }
  .ai .fields,
  .ai .checks {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
  }
  .ai .checks label {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.86rem;
  }
  .ai label,
  .ai legend {
    font-size: 0.85rem;
    color: var(--ink);
  }
  .ai fieldset {
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 12px;
  }
  .ai input:not([type='checkbox']) {
    width: 100%;
    padding: 8px;
    border: 1px solid var(--line);
    border-radius: 7px;
    color: var(--ink);
    background: var(--card);
  }
  .ai button {
    justify-self: start;
    background: var(--tint);
    border: 1px solid var(--line);
    padding: 8px 12px;
    border-radius: 7px;
    color: var(--ink);
    cursor: pointer;
    font: inherit;
    font-size: 0.84rem;
  }
  .ai button.primary {
    background: var(--primary);
    color: white;
  }
  .ai button.danger,
  .ai .failed {
    color: #af3446;
  }
  .ai button:disabled {
    opacity: 0.55;
    cursor: default;
  }
  .ai dt {
    font-weight: 600;
  }
  .ai dl {
    display: grid;
    grid-template-columns: minmax(100px, max-content) minmax(0, 1fr);
    gap: 7px 15px;
  }
  .ai dd {
    margin: 0;
  }
  .ai code,
  .ai dd {
    overflow-wrap: anywhere;
  }
  .ai .token {
    margin-top: 12px;
    padding-top: 10px;
    border-top: 1px solid var(--line);
  }
  .ai .token small {
    display: block;
  }
  .ai .notice {
    background: var(--tint);
    border: 1px solid var(--line);
    padding: 10px;
    border-radius: 8px;
  }
  .ai .credential {
    margin-top: 8px;
  }
  .ai .credential input {
    flex: 1;
  }
  .ai .scroll {
    overflow-x: auto;
  }
  .ai table {
    width: 100%;
    border-collapse: collapse;
    text-align: left;
    font-size: 0.81rem;
  }
  .ai td,
  .ai th {
    padding: 8px;
    border-bottom: 1px solid var(--line);
  }
  @media (max-width: 620px) {
    .ai .fields,
    .ai .checks {
      grid-template-columns: 1fr;
    }
    .ai dl {
      grid-template-columns: 1fr;
    }
  }
</style>
