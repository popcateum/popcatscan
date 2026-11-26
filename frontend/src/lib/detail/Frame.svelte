<script lang="ts">
  import type { Snippet } from 'svelte';
  import { CodeXml } from '@lucide/svelte';
  import './detail.css';

  let {
    title,
    subtitle = '',
    trail,
    tools,
    children,
  }: {
    title: string;
    subtitle?: string;
    trail: string;
    tools?: Snippet;
    children: Snippet;
  } = $props();
</script>

<div class="explorer container">
  <div class="explorer-heading" class:with-tools={!!tools}>
    <h1>
      {title}
      {#if subtitle}<span>{subtitle}</span>{/if}
    </h1>
    {#if tools}{@render tools()}{:else}
      <a class="explorer-api" href="/api-docs" title={trail + ' API documentation'}>
        <CodeXml size={14} /> API
      </a>
    {/if}
  </div>
  {@render children()}
</div>
