<script lang="ts">
  import type { Snippet } from 'svelte';
  import { page } from '$app/state';
  import { Menu, ChevronDown } from '@lucide/svelte';
  import { moreMenu } from './menu';
  import './more.css';
  let {
    title,
    description = '',
    subtitle = '',
    sidebar = true,
    children,
  }: {
    title: string;
    description?: string;
    subtitle?: string;
    sidebar?: boolean;
    children: Snippet;
  } = $props();
  let open = $state(false);
</script>

<svelte:head><title>{title} | PopcatScan</title></svelte:head>
<div class="more-page container">
  <div class="more-page-heading">
    <h1>{sidebar ? 'Tools' : title}</h1>
    {#if subtitle}<span>{subtitle}</span>{/if}
  </div>
  <div class:tool-layout={sidebar}>
    {#if sidebar}
      <aside class="tool-sidebar">
        <button class="tools-trigger" aria-expanded={open} onclick={() => (open = !open)}>
          <Menu size={15} /> Tools Menu <ChevronDown size={14} />
        </button>
        <nav class:expanded={open} aria-label="Tools menu">
          {#each moreMenu.slice(0, 2) as section}
            <h2>{section.title}</h2>
            {#each section.items as entry}
              <a
                href={entry.href}
                aria-current={page.url.pathname === entry.href ? 'page' : undefined}
              >
                {entry.label}
              </a>
            {/each}
          {/each}
        </nav>
      </aside>
    {/if}
    <div class="tool-content">
      {#if sidebar}<h2 class="tool-title">{title}</h2>{/if}
      {#if description}<p class="tool-description">{description}</p>{/if}
      {@render children()}
    </div>
  </div>
</div>
