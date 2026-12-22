<script lang="ts">
  import type { PageData } from '../routes/$types';
  import DatasetStatus from './DatasetStatus.svelte';
  import { DEFAULT_HEADER_TITLE } from './network';
  import PixelIcon from './PixelIcon.svelte';
  import Search from './Search.svelte';
  import PopcateumArt from './PopcateumArt.svelte';

  let { data, network }: { data: PageData; network: string } = $props();
  const slogan = $derived(
    network.toLowerCase() === 'popcateum'
      ? 'Popcateum everywhere!'
      : data.branding?.headerTitle || DEFAULT_HEADER_TITLE,
  );
</script>

<svelte:head>
  <link rel="preload" href="/fonts/ka1.ttf" as="font" type="font/ttf" crossorigin="anonymous" />
</svelte:head>
<section class="hero" aria-labelledby="hero-title">
  <div class="container hero-inner">
    <div class="hero-copy">
      <div class="network-id">
        <PixelIcon name="network" />
        {data.chainName === network ? 'Network' : data.chainName.slice(network.length).trim()}
        {#if data.overview}<span>/</span> Chain {data.overview.chainId}{/if}
        <DatasetStatus mode={data.overview?.dataMode} />
      </div>
      <h1 id="hero-title">{network}<br /><span>Block Explorer</span></h1>
      <Search />
      <nav class="examples" aria-label="Explore">
        <a href="/blocks"><PixelIcon name="blocks" size={17} /> Blocks</a>
        <span>/</span>
        <a href="/txs"><PixelIcon name="file" size={17} /> Transactions</a>
        <span>/</span>
        <a href="/charts"><PixelIcon name="chart" size={17} /> Charts</a>
      </nav>
    </div>
    <PopcateumArt />
  </div>
</section>
<div class="ticker" aria-hidden="true">
  <div class="ticker-track">
    {#each { length: 2 } as _}
      <div class="ticker-group">
        {#each { length: 5 } as _}
          <span>{slogan}</span><i class="spark"></i>
        {/each}
      </div>
    {/each}
  </div>
</div>

<style>
  .hero {
    position: relative;
    z-index: 1;
    color: white;
    background: var(--cobalt);
  }
  .hero::before {
    content: '';
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: radial-gradient(ellipse at 76% 50%, #5143ed50, transparent 57%), var(--dot-grid);
    mask-image: linear-gradient(90deg, transparent, #0005 25%, black 100%);
  }
  .hero-inner {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1.55fr) minmax(0, 1fr);
    align-items: center;
    gap: 2rem;
    padding-block: clamp(2rem, 3vw, 3rem);
  }
  .hero-copy {
    container-type: inline-size;
    position: relative;
    z-index: 1;
  }
  .network-id,
  .examples,
  .examples a {
    display: flex;
    align-items: center;
  }
  .network-id {
    flex-wrap: wrap;
    gap: 0.65rem;
    font: 0.75rem/1.5 var(--pixel);
    text-transform: uppercase;
    color: var(--mint);
  }
  .network-id span,
  .examples span {
    color: #aaa5fc;
  }
  h1 {
    font: min(8.6cqw, 4.1rem)/1.14 var(--arcade);
    word-spacing: 0.28em;
    letter-spacing: -0.035em;
    margin: 1rem 0 1.45rem;
  }
  h1 span {
    color: var(--butter);
  }
  .examples {
    gap: 0.9rem;
    margin-top: 1.15rem;
    font-size: 0.89rem;
  }
  .examples a {
    color: #efeefe;
    gap: 0.4rem;
    text-decoration: underline;
  }
  .examples a:hover {
    color: var(--butter);
  }
  .ticker {
    border-block: 3px solid var(--navy);
    overflow: hidden;
    padding-block: 0.6rem;
    background: var(--pink);
    color: var(--navy);
    box-shadow: inset 0 2px #ffe2f9, inset 0 -2px #bf98ce;
  }
  .ticker-track,
  .ticker-group {
    display: flex;
    width: max-content;
    align-items: center;
  }
  .ticker-track {
    animation: marquee 65s linear infinite;
  }
  .ticker:hover .ticker-track {
    animation-play-state: paused;
  }
  .ticker-group {
    min-width: 100vw;
    justify-content: space-around;
    gap: 2rem;
    padding-right: 2rem;
    font: 0.93rem/1.4 var(--brand);
    letter-spacing: -0.035em;
    text-transform: uppercase;
  }
  .spark {
    width: 1.2rem;
    background: currentColor;
  }
  @keyframes marquee {
    to { transform: translateX(-50%); }
  }
  @media (prefers-reduced-motion: reduce) {
    .ticker-track {
      animation: none;
    }
  }
  @media (max-width: 1050px) {
    .hero-inner {
      gap: 1rem;
    }
  }
  @media (max-width: 760px) {
    .hero-inner {
      grid-template-columns: minmax(0, 1fr);
      max-width: 36rem;
      padding-block: 2rem 1.3rem;
      gap: 1.45rem;
    }
    .hero-inner :global(.illustration) {
      width: min(66%, 15rem);
    }
    h1 {
      margin-block: 0.85rem 1.2rem;
    }
    .network-id {
      gap: 0.5rem;
      font-size: 0.65rem;
    }
    .ticker-group {
      font-size: 0.8rem;
      gap: 1.25rem;
      padding-right: 1.25rem;
    }
    .examples {
      gap: 0.6rem;
      font-size: 0.8rem;
    }
    .examples a {
      gap: 0.25rem;
    }
  }
  @media (max-width: 360px) {
    .network-id {
      font-size: 0.585rem;
      gap: 0.32rem;
    }
    .examples {
      gap: 0.4rem;
      font-size: 0.75rem;
    }
  }
</style>
