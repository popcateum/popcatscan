<script lang="ts">
  import type { Snippet } from 'svelte';
  import { CodeXml } from '@lucide/svelte';
  import './detail.css';

  let {
    title,
    subtitle = '',
    trail,
    logoSrc,
    logoFallback,
    tools,
    children,
  }: {
    title: string;
    subtitle?: string;
    trail: string;
    logoSrc?: string;
    logoFallback?: Snippet;
    tools?: Snippet;
    children: Snippet;
  } = $props();
</script>

<div class="explorer container">
  <div class="explorer-heading" class:with-tools={!!tools}>
    <h1>
      {#if logoSrc}<img class="title-logo" src={logoSrc} width="32" height="32" alt="" />
      {:else if logoFallback}{@render logoFallback()}{/if}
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
<style>
  .title-logo {vertical-align:middle; margin-right:.35rem; object-fit:contain}
</style>
