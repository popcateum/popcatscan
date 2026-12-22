<script lang="ts">
  import '#lib/resources/resources.css';
  import type { PageData } from './$types';
  import {
    BookOpen,
    Coins,
    Image as ImageIcon,
    Newspaper,
    Search,
    ChevronRight,
  } from '@lucide/svelte';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head><title>Knowledge Base | PopcatScan</title></svelte:head>
<div class="resources container">
  <header class="catalog-hero">
    <h1>PopcatScan Information Center</h1>
    <p>Search the knowledge base for explorer guides and answers.</p>
    <form method="GET" action="/knowledge-base" class="catalog-search">
      {#if data.category}<input type="hidden" name="category" value={data.category} />{/if}
      <input
        type="search"
        name="q"
        aria-label="Search guides"
        placeholder="Search for a topic"
        value={data.q}
      />
      <button type="submit" aria-label="Search knowledge base"><Search size={18} /></button>
    </form>
  </header>
  <nav class="topics" aria-label="Guide categories">
    {#each data.categories as c}
      <a
        class="panel topic"
        href={'/knowledge-base?' +
          new URLSearchParams({ category: c.name, ...(data.q ? { q: data.q } : {}) }) +
          '#guides'}
        aria-current={data.category === c.name ? 'page' : undefined}
      >
        {#if c.name === 'Tokens'}<Coins size={22} />{:else if c.name === 'NFTs'}<ImageIcon
            size={22}
          />{:else if c.name === 'Resources'}<Newspaper size={22} />{:else}<BookOpen
            size={22}
          />{/if}
        <strong>{c.name}</strong><span>
          {c.count}
          {c.count === 1 ? 'article' : 'articles'}
          <ChevronRight size={12} />
        </span>
      </a>
    {/each}
  </nav>
  <section class="panel section" id="guides">
    <header class="section-head">
      <h2>{data.category ? 'Articles in ' + data.category : 'Explorer guides'}</h2>
      {#if data.q || data.category}<a class="sub" href="/knowledge-base">Clear filters</a>{/if}
    </header>
    {#each data.articles as article (article.id)}<details open={article.id === data.open}>
        <summary><span>{article.category}</span>{article.title}</summary>
        <div class="answer">
          <p>{article.body}</p>
          <a href={article.href}>{article.label}</a>
        </div>
      </details>{:else}<p class="none sub">No guides match this search.</p>{/each}
  </section>
</div>

<style>
  .topics {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 175px), 1fr));
    gap: 12px;
  }
  .topic {
    display: flex;
    flex-direction: column;
    padding: 17px;
    gap: 7px;
    color: var(--ink);
  }
  .topic:hover,
  .topic[aria-current] {
    border-color: var(--blue);
    text-decoration: none;
  }
  .topic :global(svg) {
    color: var(--blue);
  }
  .topic strong {
    font-weight: 575;
    font-size: 0.96rem;
  }
  .topic span {
    font-size: 0.78rem;
    color: var(--muted);
    display: flex;
    align-items: center;
    gap: 4px;
  }
  #guides {
    scroll-margin-top: 5rem;
  }
  @media (max-width: 550px) {
    .topics {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  details + details {
    border-top: 1px solid var(--line);
  }
  summary {
    cursor: pointer;
    padding: 17px 20px;
    font-size: 0.94rem;
    font-weight: 540;
  }
  summary span {
    font-size: 0.7rem;
    color: var(--muted);
    font-weight: 500;
    background: var(--tint);
    padding: 3px 6px;
    border-radius: var(--control-radius, 4px);
    margin: 0 9px 0 4px;
  }
  details[open] summary {
    color: var(--blue);
  }
  .answer {
    padding: 0 24px 20px;
    max-width: 85ch;
    font-size: 0.86rem;
    line-height: 1.7;
    color: var(--muted);
  }
  .answer a {
    display: inline-block;
    margin-top: 7px;
  }
  .none {
    padding: 20px;
  }
</style>
