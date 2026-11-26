<script lang="ts">
  import { page } from '$app/state';
  import { Tags, Search } from '@lucide/svelte';
  import Frame from '#lib/more/ToolFrame.svelte';
  import PageLinks from '#lib/explore/PageLinks.svelte';
  import '#lib/explore/explore.css';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  let filter = $state('');
  const label = $derived(page.url.searchParams.get('label') ?? '');
  const tags = $derived(
    data.result.labels.filter((r) => r.label.toLowerCase().includes(filter.trim().toLowerCase())),
  );
</script>

<Frame title="Label Word Cloud" sidebar={false}>
  <div class="explore">
    <section class="x-panel">
      <header class="x-head">
        <h2>Address Labels</h2>
        <label class="x-toolbar">
          <Search size={15} /><input
            type="search"
            aria-label="Search labels"
            placeholder="Search labels"
            bind:value={filter}
          />
        </label>
      </header>
      <div class="x-body x-tags">
        {#each tags as item}<a
            class="x-tag"
            aria-current={item.label === label ? 'page' : undefined}
            href={'?' + new URLSearchParams({ label: item.label })}
          >
            <Tags size={14} />{item.label}<span>{item.count.toLocaleString('en-US')}</span>
          </a>{:else}<p class="x-state">
            {filter ? 'No matching labels.' : 'No indexed labels.'}
          </p>{/each}
      </div>
    </section>
    {#if label}<section class="x-panel">
        <header class="x-head">
          <div>
            <h2>{label}</h2>
            <p class="x-notes">{data.result.count.toLocaleString('en-US')} matching addresses</p>
          </div>
          <form class="x-toolbar" method="GET">
            <input type="hidden" name="label" value={label} /><input
              type="search"
              name="q"
              aria-label="Filter addresses"
              placeholder="Address or name"
              value={page.url.searchParams.get('q') ?? ''}
            /><button class="x-btn">Find</button>
          </form>
        </header>
        <div class="x-scroll">
          <table class="x-table">
            <thead><tr><th>Address</th><th>Name</th></tr></thead><tbody>
              {#each data.result.rows as row}<tr>
                  <td><a class="x-addr" href={'/address/' + row.address}>{row.address}</a></td><td>
                    {row.name === row.address ? '—' : row.name}
                  </td>
                </tr>{:else}<tr>
                  <td colspan="2" class="x-state">No matching addresses.</td>
                </tr>{/each}
            </tbody>
          </table>
        </div>
        <PageLinks page={data.result.page} count={data.result.count} />
      </section>{/if}
  </div>
</Frame>

<style>
  .x-tag[aria-current] {
    border-color: var(--blue);
    color: var(--blue);
  }
  .x-tags {
    min-height: 68px;
  }
</style>
