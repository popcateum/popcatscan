<script lang="ts">
  import '../app.css';
  import type { LayoutProps } from './$types';
  import { page } from '$app/state';
  import PixelIcon from '#lib/PixelIcon.svelte';
  import Header from '#lib/Header.svelte';
  import { defaultFavicon, defaultSiteLogo, popcateum } from '#lib/design.ts';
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
  {#if popcateum}
    <link rel="preload" href="/fonts/pcsenior.ttf" as="font" type="font/ttf" crossorigin="anonymous" />
    <link rel="preload" href="/fonts/kongtext.ttf" as="font" type="font/ttf" crossorigin="anonymous" />
  {/if}
  <link rel="icon" href={data.branding?.favicon || defaultFavicon} />
  <meta
    name="description"
    content="Search indexed EVM blocks, transactions and addresses on PopcatScan."
  />
</svelte:head>
<div class="site">
  <a class="skip" href="#main">Skip to content</a>
  <Header {data} />
  <main class:workspace={popcateum && page.url.pathname !== '/'} id="main">{@render children()}</main>
  <footer>
    <div class="container">
      <div class="footbar">
        <a
          class="rss bevel"
          href="/newsletter/feed.xml"
          title="Newsletter RSS"
          aria-label="Newsletter RSS"
        >
          <Rss size={15} />
        </a>
        <a class="top" href="#top">
          {#if popcateum}<PixelIcon name="up" size={16} />{:else}<ArrowUpToLine size={14} />{/if}
          Back to Top
        </a>
      </div>
      <div class="directory">
        <div class="about">
          <div class="powered">
            <img src={data.branding?.siteLogo || defaultSiteLogo} alt="" width={popcateum ? 25 : 26} height={popcateum ? 33 : 26} />
            Powered by {network}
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
  }
  footer {
    margin-top: auto;
  }
  .footbar,
  .powered,
  .top,
  .base {
    display: flex;
    align-items: center;
  }
  .footbar {
    justify-content: space-between;
  }
  footer a {
    color: var(--ink);
    font-size: 0.85rem;
  }
  footer a:hover {
    color: var(--blue);
  }
  .rss {
    display: grid;
    place-items: center;
  }
  .top {
    gap: 6px;
  }
  .directory {
    display: grid;
  }
  .about p {
    font-size: 0.86rem;
    margin-top: 10px;
    color: var(--muted);
  }
  .directory h2 {
    margin-bottom: 10px;
  }
  .directory section a {
    display: table;
    margin: 6px 0;
  }
  .base {
    gap: 7px;
    color: var(--muted);
    font-size: 0.8rem;
  }
  .skip {
    position: fixed;
    z-index: 100;
    inset: 0.6rem auto auto 0.6rem;
    padding: 0.5rem;
    background: var(--panel);
    transform: translateY(-180%);
  }
  .skip:focus {
    transform: none;
  }

  :global(:where([data-design='classic'])) {
    main {
      background: linear-gradient(var(--paper), var(--panel) 85rem);
    }
    footer {
      background: var(--tint);
      border-top: 1px solid var(--line);
    }
    .footbar {
      padding: 14px 0;
      border-bottom: 1px solid var(--line);
    }
    footer a:hover {
      text-decoration: none;
    }
    .rss {
      width: 30px;
      height: 30px;
      background: var(--panel);
      border: 1px solid var(--line);
      border-radius: 50%;
    }
    .top {
      font-size: 0.82rem;
    }
    .directory {
      grid-template-columns: 1.7fr repeat(3, 1fr);
      padding: 34px 0 32px;
      gap: 28px;
    }
    .powered {
      font-size: 1.17rem;
      gap: 8px;
      font-weight: 500;
    }
    .directory h2 {
      font-size: 0.95rem;
      font-weight: 500;
    }
    .base {
      padding: 14px 0;
      border-top: 1px solid var(--line);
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
  }

  :global(:where([data-design='popcateum'])) {
    .workspace {
      width: min(calc(100% - 2.5rem), 84rem);
      margin: 0.6rem auto 2rem;
      background: var(--paper);
      border: 2px solid;
      border-color: var(--edge);
      box-shadow: var(--shadow);
    }
    footer {
      background: var(--desktop);
      border-top: 3px solid var(--edge-light);
    }
    .footbar {
      padding: 1rem 0;
      border-bottom: 1px dashed var(--edge-dark);
    }
    .rss {
      width: 32px;
      height: 32px;
    }
    .top {
      font: 0.75rem/1.5 var(--pixel);
    }
    .directory {
      grid-template-columns: 1.45fr 1fr 1fr 1.2fr;
      padding: 2rem 0;
      gap: 1.8rem;
      overflow-wrap: anywhere;
    }
    .powered {
      font: 0.875rem/1.6 var(--brand);
      text-transform: uppercase;
      gap: 0.55rem;
    }
    .powered img {
      object-fit: contain;
    }
    .about p {
      max-width: 35ch;
    }
    .directory h2 {
      font: 0.81rem/1.6 var(--pixel);
    }
    .base {
      padding: 1rem 0;
      border-top: 1px dashed var(--edge-dark);
      overflow-wrap: anywhere;
    }
    @media (max-width: 900px) {
      .directory {
        grid-template-columns: repeat(3, 1fr);
        gap: 1.2rem;
      }
      .about {
        grid-column: 1/-1;
      }
      .about p {
        max-width: none;
      }
    }
    @media (max-width: 767px) {
      .workspace {
        width: 100%;
        margin: 0 auto 1.25rem;
        border-inline: 0;
        box-shadow: none;
      }
      .directory {
        grid-template-columns: repeat(2, minmax(0, 1fr));
        gap: 1rem 0.75rem;
        padding: 1.4rem 0;
      }
      .directory h2 {
        font-size: 0.72rem;
      }
      .directory section:last-child {
        grid-column: 1/-1;
      }
    }
  }
</style>
