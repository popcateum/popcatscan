<script lang="ts">
  import { publicApiRoutes as routes } from '#lib/public-api.ts';

  const groups = [
    {
      id: 'chain-api',
      name: 'Blockchain',
      match: (path: string) => /^\/(block|tx|transactions|overview|indexing|native-transfers|estimate-transfer|contract\/|verification)/.test(path),
    },
    { id: 'address-api', name: 'Addresses', match: (path: string) => path.startsWith('/address') },
    {
      id: 'asset-api',
      name: 'Tokens & NFTs',
      match: (path: string) => /^\/(token|nft)/.test(path),
    },
    {
      id: 'resource-api',
      name: 'Statistics & Search',
      match: (path: string) => /^\/(resources|search)/.test(path),
    },
    { id: 'more-api', name: 'More tools', match: (path: string) => /^\/(tools|contract-tools|more|services)\//.test(path) },
  ];
</script>

<svelte:head><title>Explorer API | PopcatScan</title></svelte:head>
<div class="container docs">
  <aside aria-label="API documentation">
    <a href="#api-overview">Overview</a>{#each groups as group}<a href={'#' + group.id}>
        {group.name}
      </a>{/each}<a href="#units">Pagination &amp; units</a>
  </aside>
  <article>
    <h1 id="api-overview">Explorer API</h1>
    <p class="intro">
      Use the explorer’s <code>/api</code> prefix with the paths below.
      For example, <a href="/api/overview" data-sveltekit-reload><code>GET /api/overview</code></a> returns the latest network activity.
    </p>
    {#each groups as group}
      <section class="panel" id={group.id}>
        <header><h2>{group.name}</h2></header>
        {#each routes.filter(([path]) => group.match(path)) as [path, description, method] (method + path)}
          <div class="endpoint">
            <div><span>{method ?? 'GET'}</span> <code>{path}</code></div>
            <p>{description}</p>
          </div>
        {/each}
      </section>
    {/each}
    <section class="panel guide" id="units">
      <h2>Pagination &amp; units</h2>
      <p>
        List endpoints accept <code>page</code> (starting at 1) and <code>pageSize</code> (1–100,
        default 25). Responses include <code>items</code>, <code>total</code>, <code>page</code> and
        <code>pageSize</code>. Native currency values are decimal strings in wei. Token amounts and
        NFT identifiers are decimal strings in contract base units. Block timestamps are Unix
        seconds. Blockchain lists also return <code>status</code> and <code>note</code> to describe node
        availability and coverage. Validator deposit and withdrawal amounts use gwei.
      </p>
    </section>
  </article>
</div>

<style>
  .docs {
    padding-block: 26px 54px;
    display: grid;
    grid-template-columns: 195px minmax(0, 1fr);
    align-items: start;
    gap: 32px;
  }
  aside {
    position: sticky;
    top: 74px;
    display: grid;
    gap: 2px;
    padding: 6px 10px 6px 0;
    border-right: 1px solid var(--line);
  }
  aside a {
    padding: 6px 10px;
    font-size: 0.87rem;
    color: var(--muted);
    border-radius: var(--control-radius, 5px);
  }
  aside a:hover {
    color: var(--blue);
    background: var(--tint);
    text-decoration: none;
  }
  article section,
  h1 {
    scroll-margin-top: 72px;
  }
  .intro {
    color: var(--muted);
    margin: 0 0 18px;
  }
  @media (max-width: 750px) {
    .docs {
      grid-template-columns: 1fr;
      gap: 12px;
    }
    aside {
      position: static;
      display: flex;
      flex-wrap: wrap;
      border-right: 0;
      padding: 0;
      gap: 4px;
    }
    aside a {
      border: 1px solid var(--line);
      font-size: 0.77rem;
    }
  }
  h1 {
    font-size: 1.52rem;
    letter-spacing: -0.04em;
    margin-bottom: 18px;
  }
  h2 {
    font-size: 1.04rem;
  }
  header,
  .guide {
    padding: 20px;
  }
  .panel {
    margin-bottom: 17px;
    overflow: hidden;
  }
  .panel p {
    font-size: 0.86rem;
    color: var(--muted);
    line-height: 1.7;
  }
  .guide p {
    margin-top: 5px;
  }
  .endpoint {
    border-top: 1px solid var(--line);
    display: grid;
    grid-template-columns: 1fr 1.1fr;
    gap: 15px;
    align-items: center;
    padding: 13px 20px;
  }
  .endpoint span {
    color: var(--green);
    background: var(--tint);
    font-size: 0.68rem;
    font-weight: 650;
    padding: 3px 6px;
    border-radius: var(--control-radius, 4px);
    margin-right: 6px;
  }
  .endpoint code {
    font-size: 0.84rem;
    overflow-wrap: anywhere;
  }
  code {
    color: var(--ink);
  }
  @media (max-width: 660px) {
    .endpoint {
      grid-template-columns: 1fr;
      gap: 4px;
    }
  }
</style>
