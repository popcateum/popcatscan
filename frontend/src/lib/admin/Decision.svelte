<script lang="ts">
  import { onMount } from 'svelte';
  import { invalidateAll } from '$app/navigation';
  import { runAdmin, label } from './client';
  let { kind, item }: { kind: 'report' | 'submission'; item: Record<string, any> } = $props();
  const report = $derived(kind === 'report');
  let ready = $state(false);
  onMount(() => {
    ready = true;
  });
  let active = $state(false),
    issue = $state(''),
    message = $state(''),
    reason = $state(''),
    hours = $state<number | undefined>(undefined);
  let chosen = $state('');
  const action = $derived(
    chosen || item.proposal?.action || item.proposal?.decision || (report ? 'warn' : 'approve'),
  );
  const options = $derived(
    report
      ? ['warn', 'hide_link', 'hide_image', 'dismiss', 'request_info', 'restore']
      : ['approve', 'reject'],
  );
  async function send(op: string) {
    issue = '';
    message = '';
    if (op !== 'claim_report' && !reason.trim()) {
      issue = 'Enter a reason before saving.';
      return;
    }
    active = true;
    try {
      const base = {
        expected_version: item.version,
        idempotency_key: crypto.randomUUID(),
        reason: reason.trim(),
      };
      const args = report
        ? {
            ...base,
            report_id: item.id,
            action,
            ...(hours ? { hours } : {}),
            target_fingerprint: item.current?.fingerprint,
          }
        : { ...base, submission_id: item.id, decision: action };
      await runAdmin(op, args);
      await invalidateAll();
      reason = '';
      message = 'Saved.';
      chosen = '';
    } catch (e) {
      issue = e instanceof Error ? e.message : 'Unable to save.';
    } finally {
      active = false;
    }
  }
</script>

<section class="adm-card">
  <h2>Review decision</h2>
  {#if item.proposal}<div class="adm-muted">
      <strong>Proposed {label(item.proposal.action ?? item.proposal.decision)}</strong> · {item
        .proposal.reason}
    </div>{/if}
  {#if !report && item.status !== 'pending'}<p>
      {label(item.status)} · {item.reason ?? 'Previously reviewed'}
    </p>
  {:else}<fieldset class="adm-form adm-fieldset" disabled={!ready || active}>
      <label>
        Action<select
          aria-label="Action"
          value={action}
          onchange={(e) => (chosen = e.currentTarget.value)}
        >
          {#each options as opt}<option value={opt}>{label(opt)}</option>{/each}
        </select>
      </label>
      {#if report && ['warn', 'hide_link', 'hide_image'].includes(action)}<label>
          Duration in hours (optional)<input
            type="number"
            min="1"
            max="168"
            bind:value={hours}
            placeholder="Until restored"
          />
        </label>{/if}
      <label>
        Reason<textarea
          rows="3"
          maxlength="1000"
          bind:value={reason}
          placeholder="Record the evidence for this decision"></textarea>
      </label>
      <div class="adm-controls">
        <button
          class="adm-primary"
          disabled={active || !reason.trim()}
          onclick={() => send(report ? 'apply_report_action' : 'decide_submission')}
        >
          Apply decision
        </button>
        <button
          class="adm-button"
          disabled={active || !reason.trim()}
          onclick={() => send(report ? 'propose_report_action' : 'propose_submission_decision')}
        >
          Propose
        </button>
        {#if report}<button
            class="adm-button"
            disabled={active}
            onclick={() => send('add_report_note')}
          >
            Add internal note
          </button><button
            class="adm-button"
            disabled={active}
            onclick={() => send('claim_report')}
          >
            Claim report
          </button>{/if}
      </div>
    </fieldset>{/if}
  {#if issue}<p class="adm-error" role="alert">{issue}</p>{/if}{#if message}<p
      class="adm-success"
      role="status"
    >
      {message}
    </p>{/if}
</section>
