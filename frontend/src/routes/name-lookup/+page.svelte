<script lang="ts">
  import Frame from '#lib/more/ToolFrame.svelte';
  import PageLinks from '#lib/explore/PageLinks.svelte';
  import { utc } from '#lib/explore/data.ts';
  import { short } from '#lib/format.ts';
  import '#lib/explore/explore.css';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  const names = $derived(data.result);
</script>

<Frame title="Domain Name Lookup" sidebar={false}>
  <div class="explore">
    <section class="x-panel x-body">
      <h2>Popcateum Name Service</h2>
      <p class="x-notes">
        Look up a .popcat.me name or check the current primary name for a POP address.
        Legacy nicknames may return multiple addresses.
      </p>
      <form method="GET" class="x-toolbar lookup">
        <input
          class="grow"
          aria-label="PNS name, address or legacy nickname"
          name="q"
          required
          maxlength="256"
          placeholder="alice.popcat.me or 0x…"
          value={data.q}
        /><button class="x-btn primary">Search</button>
      </form>
      {#if data.match}
        <div class="answer" aria-live="polite">
          {#if 'address' in data.match}
            <strong>{data.match.name}</strong>
            <a class="x-addr" href={'/address/' + data.match.address.toLowerCase()}>{data.match.address}</a>
          {:else}<p>{data.match.issue}</p>{/if}
        </div>
      {/if}
      {#if !names.registry && !data.match}<p class="x-help">
          Legacy nickname lookup is unavailable on this network.
        </p>
      {:else if names.registry && names.q && !data.domain}<div class="answer" aria-live="polite">
          <h3>Legacy nickname registry</h3>
          {#if names.issue}<p>{names.issue}</p>
          {:else if names.name != null}<strong>{names.name || 'No nickname registered.'}</strong>
          {:else if names.addresses?.length}<h3>Registered addresses</h3>
            {#each names.addresses as address}<a class="x-addr" href={'/address/' + address}>
                {address}
              </a>{/each}
          {:else}<strong>No addresses registered for this nickname.</strong>{/if}
          <small class="x-muted">
            Registry <a href={'/address/' + names.registry}>{short(names.registry)}</a> at
            <a href={'/block/' + names.block}>block {names.block?.toLocaleString('en-US')}</a>
          </small>
        </div>{/if}
    </section>
    <section class="x-panel">
      <header class="x-head">
        <h2>Legacy PNS Nickname Updates</h2>
        <span class="x-muted">
          {names.count.toLocaleString('en-US')} indexed direct registrations and updates
        </span>
      </header>
      <div class="x-scroll">
        <table class="x-table">
          <thead>
            <tr>
              <th>#</th><th>Address</th><th>Time (UTC)</th><th>PNS Nickname</th><th>Transaction</th>
            </tr>
          </thead><tbody>
            {#each names.rows as row, i}<tr>
                <td>{(names.page - 1) * 25 + i + 1}</td><td>
                  <a class="x-addr" href={'/address/' + row.owner} title={row.owner}>
                    {short(row.owner, 7)}
                  </a>
                </td><td>{utc(row.time)}</td><td>
                  {#if row.name}<a href={'?' + new URLSearchParams({ q: row.name })}>
                      {row.name}
                    </a>{:else}Cleared{/if}
                </td><td>
                  <a class="x-addr" href={'/tx/' + row.tx} title={row.tx}>{short(row.tx, 6)}</a>
                </td>
              </tr>
            {:else}<tr><td colspan="5" class="x-state">No indexed PNS updates.</td></tr>{/each}
          </tbody>
        </table>
      </div>
      <PageLinks page={names.page} count={names.count} />
    </section>
  </div>
</Frame>

<style>
  .lookup {
    max-width: 670px;
    margin: 16px 0 4px;
  }
  .answer {
    display: grid;
    gap: 8px;
    padding: 12px 14px;
    margin-top: 16px;
    border-radius: 6px;
    background: var(--tint);
    font-size: 0.86rem;
    overflow-wrap: anywhere;
  }
</style>
