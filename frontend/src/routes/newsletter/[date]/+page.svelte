<script lang="ts">
  import '#lib/resources/resources.css';
  import { ChevronRight } from '@lucide/svelte';
  import { dayLabel } from '#lib/resources/data.ts';
  import { count } from '#lib/format.ts';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  const d = $derived(data.issue);
</script>

<svelte:head><title>{d.date} Network Digest | PopcatScan</title></svelte:head>
<div class="resources container publication">
  <nav class="publication-crumb" aria-label="Breadcrumb">
    <a href="/knowledge-base">Information Center</a><ChevronRight size={13} /><a href="/newsletter">
      Newsletter
    </a>
  </nav>
  <div class="heading ruled">
    <div>
      <h1>{dayLabel(d.date)}</h1>
      <p class="sub">
        {data.chainName} · {data.complete ? 'Daily issue' : 'Current UTC day · updating'}
      </p>
    </div>
  </div>
  <section class="panel">
    <div class="section-head"><h2>Network digest</h2></div>
    <article>
      <p>
        During this UTC day, the explorer recorded <strong>{count(d.blocks)} blocks</strong>
        containing <strong>{count(d.transactions)} transactions</strong>. Together they used {BigInt(
          d.gasUsed,
        ).toLocaleString('en-US')} gas.
      </p>
      <p>
        Token contracts emitted {count(d.tokenTransfers - d.nftTransfers)} indexed ERC-20 transfers. NFT
        collections accounted for {count(d.nftTransfers)} transfer entries, including ERC-1155 batch items.
      </p>
      <div class="resource-links">
        <a href="/charts">Network charts</a><a href="/tokentxns">Token transfers</a><a
          href="/nft-transfers"
        >
          NFT transfers
        </a>
      </div>
    </article>
  </section>
</div>

<style>
  article {
    padding: 23px;
    line-height: 1.8;
    max-width: 85ch;
  }
  article p + p {
    margin: 12px 0 18px;
  }
  .resource-links {
    font-size: 0.84rem;
  }
</style>
