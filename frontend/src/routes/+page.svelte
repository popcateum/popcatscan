<script lang="ts">
  import type { PageData } from './$types';
  import LatestBlockRefresh from '#lib/LatestBlockRefresh.svelte';
  import { ArrowUpRight } from '@lucide/svelte';
  import Search from '#lib/Search.svelte';
  import { popcateum } from '#lib/design.ts';
  import PopcateumHero from '#lib/PopcateumHero.svelte';
  import HeroArt from '#lib/HeroArt.svelte';
  import OverviewStats from '#lib/OverviewStats.svelte';
  import Feed from '#lib/Feed.svelte';
  let { data }: { data: PageData } = $props();
  const network = $derived(data.chainName.replace(/\s+(Mainnet|Network)$/i, ''));
</script>

<svelte:head><title>{network} Blockchain Explorer | PopcatScan</title></svelte:head>
<LatestBlockRefresh hash={data.overview?.latestBlocks[0]?.hash ?? null} live={data.overview?.dataMode === 'live'} />
{#if popcateum}
  <PopcateumHero {data} {network} />
{:else}
  <section class="hero">
    <HeroArt />
    <div class="container hero-inner">
      <h1>The {network} Blockchain Explorer</h1>
      <div class="search-wrap"><Search /></div>
      <div class="examples">
        <span>Explore:</span><a href="/blocks">Blocks <ArrowUpRight size={12} /></a><i></i><a
          href="/txs"
        >
          Transactions <ArrowUpRight size={12} />
        </a><i></i><a href="/charts">Charts <ArrowUpRight size={12} /></a>
      </div>
    </div>
  </section>
{/if}
<div class="container dashboard">
  <OverviewStats {data} />
  <div class="feeds">
    {#each data.feeds as kind, position (position)}
      <Feed
        {kind}
        {position}
        overview={data.overview}
        now={data.now}
        events={data.feedEvents[position]}
      />
    {/each}
  </div>
</div>

<style>
  .hero {
    position: relative;
    background: #081d35;
    color: #fff;
    padding: 56px 0 99px;
  }
  .hero-inner {
    position: relative;
    z-index: 2;
  }
  .hero h1 {
    font-size: 1.23rem;
    font-weight: 500;
    line-height: 1.23;
    margin: 0 0 12px;
  }
  .search-wrap {
    width: calc(58.333% - 10px);
  }
  .examples {
    display: flex;
    align-items: center;
    gap: 10px;
    color: #b0c2da;
    font-size: 0.76rem;
    margin-top: 13px;
  }
  .examples > a {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    color: #d7e9fb;
  }
  .examples > a :global(svg) {
    opacity: 0.78;
  }
  .examples i {
    width: 2px;
    height: 2px;
    background: #a9bcd0;
    border-radius: 50%;
  }
  .feeds {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  :global(:where([data-design='classic'])) {
    .dashboard {
      position: relative;
      margin-top: -48px;
      padding-bottom: clamp(24px, 3vw, 48px);
    }
    .feeds {
      margin-top: 16px;
      gap: 16px;
    }
    @media (max-width: 991px) {
      .feeds {
        grid-template-columns: 1fr;
      }
      .search-wrap {
        width: 75%;
      }
      .hero {
        padding-top: 35px;
      }
    }
    @media (max-width: 720px) {
      .search-wrap {
        width: 100%;
      }
      .hero {
        padding: 30px 0 61px;
      }
      .dashboard {
        margin-top: -29px;
      }
      .hero h1 {
        margin-bottom: 15px;
      }
    }
  }
  :global(:where([data-design='popcateum'])) {
    .dashboard {
      padding-block: 2rem 3.5rem;
    }
    .feeds {
      margin-top: 1.5rem;
      gap: 1.5rem;
    }
    @media (max-width: 1050px) {
      .feeds {
        grid-template-columns: 1fr;
      }
    }
    @media (max-width: 760px) {
      .dashboard {
        padding-block: 1.4rem 2.25rem;
      }
      .feeds {
        margin-top: 1.2rem;
        gap: 1.2rem;
      }
    }
  }
</style>
