<script lang="ts">
  import '#lib/resources/resources.css';
  import {
    BookOpen,
    Code2,
    ExternalLink,
    Globe,
    Image as ImageIcon,
    Search,
    ChevronRight,
    Layers3,
  } from '@lucide/svelte';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  function filterPath(category: string) {
    const params = new URLSearchParams();
    if (data.q) params.set('q', data.q);
    if (category) params.set('category', category);
    return '/directory' + (params.size ? '?' + params : '');
  }
</script>

<svelte:head><title>{data.chainName} Directory | PopcatScan</title></svelte:head>
<div class="resources container">
  <header class="catalog-hero">
    <h1>{data.chainName} Directory</h1>
    <p>Explore network resources, token standards and developer tools.</p>
    <form action="/directory" method="GET" class="catalog-search">
      {#if data.category}<input type="hidden" name="category" value={data.category} />{/if}
      <input
        name="q"
        type="search"
        aria-label="Search directory"
        placeholder="Search the directory"
        value={data.q}
      />
      <button aria-label="Search directory entries" title="Search"><Search size={18} /></button>
    </form>
  </header>
  <div class="resource-layout">
    <aside class="side">
      <nav aria-label="Resource categories">
        <a href={filterPath('')} aria-current={!data.category ? 'page' : undefined}>Explore</a>
        {#each data.categories as c}<a
            href={filterPath(c)}
            aria-current={data.category === c ? 'page' : undefined}
          >
            {c}
          </a>{/each}
      </nav>
    </aside>
    <section>
      <div class="directory-head">
        <h2>{data.category || (data.q ? 'Search results' : 'Explore resources')}</h2>
        {#if data.q || data.category}<a href="/directory">Clear filters</a>{/if}
      </div>
      <div class="entries">
        {#each data.entries as e}
          <article class="panel entry">
            <header>
              <span class="icon">
                {#if e.category === 'Token standards'}<BookOpen
                    size={19}
                  />{:else if e.category === 'Network'}<Globe
                    size={19}
                  />{:else if e.category === 'NFT marketplaces'}<ImageIcon
                    size={19}
                  />{:else if e.category === 'Token contracts'}<Layers3 size={19} />{:else}<Code2
                    size={19}
                  />{/if}
              </span>
              <h3><a href={e.href}>{e.title}</a></h3>
            </header>
            <div class="entry-body">
              <span class="tag">{e.category}</span>
              <p>{e.description}</p>
            </div>
            <a class="entry-footer" href={e.href} aria-label={'View ' + e.title}>
              View More {#if e.href.startsWith('https:')}<ExternalLink
                  size={12}
                />{:else}<ChevronRight size={12} />{/if}
            </a>
          </article>
        {:else}<p class="sub">No resources match this filter.</p>{/each}
      </div>
    </section>
  </div>
</div>

<style>
  .directory-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 12px;
  }
  .directory-head a {
    font-size: 0.8rem;
  }
  .entries {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 15px;
  }
  .entry {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .entry header {
    display: flex;
    gap: 9px;
    align-items: center;
    padding: 16px 16px 8px;
  }
  .entry h3 {
    font-size: 0.94rem;
    font-weight: 570;
  }
  .entry h3 a {
    color: var(--ink);
  }
  .icon {
    border-radius: var(--control-radius, 7px);
    background: var(--accent-tint);
    color: var(--blue);
    width: 31px;
    height: 31px;
    display: grid;
    place-items: center;
    flex: none;
  }
  .entry-body {
    padding: 0 16px 14px;
    flex: 1;
  }
  .tag {
    background: var(--tint);
    font-size: 0.68rem;
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 5px);
    padding: 2px 6px;
  }
  .entry p {
    font-size: 0.84rem;
    color: var(--muted);
    margin-top: 8px;
  }
  .entry-footer {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 6px;
    border-top: 1px solid var(--line);
    font-size: 0.78rem;
    padding: 8px;
  }
  @media (max-width: 1100px) {
    .entries {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  @media (max-width: 560px) {
    .entries {
      grid-template-columns: 1fr;
    }
  }
</style>
