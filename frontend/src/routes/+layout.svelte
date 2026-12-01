<script lang="ts">
  import '../app.css';
  import type { LayoutProps } from './$types';
  import Header from '#lib/Header.svelte';
  import { ArrowUpToLine, Rss } from '@lucide/svelte';
  let { data, children }: LayoutProps = $props();
  const network = $derived(data.chainName.replace(/\s+(Mainnet|Network)$/i, ''));
  const columns = [
    {
      name: 'Blockchain',
      links: [
        ['Blocks', '/blocks'],
        ['Transactions', '/txs'],
        ['Top Accounts', '/accounts'],
        ['Verified Contracts', '/contractsVerified'],
      ],
    },
    {
      name: 'Resources',
      links: [
        ['Charts & Stats', '/charts'],
        ['Top Statistics', '/topstat'],
        ['Directory', '/directory'],
        ['Knowledge Base', '/knowledge-base'],
      ],
    },
    {
      name: 'Products & Services',
      links: [
        ['Token Tracker', '/tokens'],
        ['NFT Tracker', '/nft-top-contracts'],
        ['Explorer API', '/api-docs'],
        ['Administration', '/admin'],
        ['Newsletter', '/newsletter'],
      ],
    },
  ];
</script>

<svelte:head>
  <link rel="icon" href={data.branding?.favicon || '/brand.svg'} />
  <meta
    name="description"
    content="Search indexed EVM blocks, transactions and addresses on PopcatScan."
  />
</svelte:head>
<div class="site">
  <Header {data} />
  <main>{@render children()}</main>
  <footer>
    <div class="container">
      <div class="footbar">
        <a
          class="rss"
          href="/newsletter/feed.xml"
          title="Newsletter RSS"
          aria-label="Newsletter RSS"
        >
          <Rss size={15} />
        </a>
        <a class="top" href="#top"><ArrowUpToLine size={14} /> Back to Top</a>
      </div>
      <div class="directory">
        <div class="about">
          <div class="powered">
            <img src={data.branding?.siteLogo || '/brand.svg'} alt="" width="26" height="26" /> Powered by {network}
          </div>
          <p>PopcatScan is a block explorer for the {network} network.</p>
        </div>
        {#each columns as group}
          <section>
            <h2>{group.name}</h2>
            {#each group.links as [label, href]}
              <a {href} data-sveltekit-reload={href === '/admin' || undefined}>{label}</a>
            {/each}
          </section>
        {/each}
      </div>
      <div class="base">PopcatScan <span>·</span> {data.chainName}</div>
    </div>
  </footer>
</div>

<style>
  .site {
    display: flex;
    flex-direction: column;
    min-height: 100vh;
  }
  main {
    flex: 1;
    min-width: 0;
    background: linear-gradient(var(--paper), var(--panel) 85rem);
  }
  footer {
    margin-top: auto;
    background: var(--tint);
    border-top: 1px solid var(--line);
  }
  .footbar,
  .powered,
  .top,
  .base {
    display: flex;
    align-items: center;
  }
  .footbar {
    padding: 14px 0;
    border-bottom: 1px solid var(--line);
    justify-content: space-between;
  }
  footer a {
    color: var(--ink);
    font-size: 0.85rem;
  }
  footer a:hover {
    text-decoration: none;
    color: var(--blue);
  }
  .rss {
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 50%;
  }
  .top {
    gap: 6px;
    font-size: 0.82rem;
  }
  .directory {
    display: grid;
    grid-template-columns: 1.7fr repeat(3, 1fr);
    padding: 34px 0 32px;
    gap: 28px;
  }
  .powered {
    font-size: 1.17rem;
    gap: 8px;
    font-weight: 500;
  }
  .about p {
    font-size: 0.86rem;
    margin-top: 10px;
    color: var(--muted);
  }
  .directory h2 {
    font-size: 0.95rem;
    margin-bottom: 10px;
    font-weight: 500;
  }
  .directory section a {
    display: table;
    margin: 6px 0;
  }
  .base {
    padding: 14px 0;
    border-top: 1px solid var(--line);
    gap: 7px;
    color: var(--muted);
    font-size: 0.8rem;
  }
  @media (max-width: 700px) {
    .directory {
      grid-template-columns: 1fr 1fr;
      gap: 20px 12px;
      padding: 22px 0;
    }
    .about {
      grid-column: 1/-1;
    }
  }
</style>
