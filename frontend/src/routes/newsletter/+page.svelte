<script lang="ts">
  import '#lib/resources/resources.css';
  import { Rss, ChevronRight, ArrowUpRight } from '@lucide/svelte';
  import { dayLabel } from '#lib/resources/data.ts';
  import { count } from '#lib/format.ts';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
</script>

<svelte:head>
  <title>Newsletter | PopcatScan</title>
  <link
    rel="alternate"
    type="application/rss+xml"
    title="PopcatScan network digest"
    href="/newsletter/feed.xml"
  />
</svelte:head>
<div class="resources container publication">
  <nav class="publication-crumb" aria-label="Breadcrumb">
    <a href="/knowledge-base">Information Center</a><ChevronRight size={13} /> Newsletter
  </nav>
  <header class="heading ruled">
    <div>
      <h1>Network Newsletter</h1>
      <p class="sub">Daily block, transaction and token activity on {data.chainName}.</p>
    </div>
    <a class="action" href="/newsletter/feed.xml"><Rss size={14} /> Subscribe via RSS</a>
  </header>
  {#if data.latest}<a class="panel latest" href={'/newsletter/' + data.latest.date}>
      <div>
        <span class="sub">Current issue · updating</span>
        <h2>{dayLabel(data.latest.date)}</h2>
        <p>
          {count(data.latest.blocks)} indexed blocks and {count(data.latest.transactions)} transactions.
        </p>
      </div>
      <ArrowUpRight size={18} />
    </a>{/if}
  <section class="panel section">
    <div class="section-head">
      <h2>Published issues</h2>
      <span class="sub">Daily network digest</span>
    </div>
    <div class="scroll">
      <table>
        <thead>
          <tr><th>Issue</th><th>Blocks</th><th>Transactions</th><th>Asset transfers</th></tr>
        </thead>
        <tbody>
          {#each data.issues as issue}<tr>
              <td><a href={'/newsletter/' + issue.date}>{dayLabel(issue.date)}</a></td><td>
                {count(issue.blocks)}
              </td><td>{count(issue.transactions)}</td><td>{count(issue.tokenTransfers)}</td>
            </tr>
          {:else}<tr>
              <td class="empty-row" colspan="4">
                The first issue will appear once an indexed UTC day ends.
              </td>
            </tr>{/each}
        </tbody>
      </table>
    </div>
  </section>
</div>

<style>
  .latest {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 18px 20px;
    gap: 16px;
    color: var(--ink);
  }
  .latest:hover {
    text-decoration: none;
    border-color: var(--blue);
  }
  .latest h2 {
    margin: 3px 0;
  }
  .latest p {
    font-size: 0.84rem;
    color: var(--muted);
  }
  .latest :global(svg) {
    color: var(--blue);
  }
</style>
