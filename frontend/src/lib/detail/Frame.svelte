<script lang="ts">
  import type { Snippet } from 'svelte';
  import { popcateum } from '../design.ts';
  import PixelIcon from '../PixelIcon.svelte';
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
    {#if popcateum}<span class="ridges"></span>{/if}
    {#if tools}{@render tools()}{:else}
      <a class="explorer-api bevel" href="/api-docs" title={trail + ' API documentation'}>
        {#if popcateum}<PixelIcon name="code" size={17} />{:else}<CodeXml size={14} />{/if} API
      </a>
    {/if}
  </div>
  {@render children()}
</div>
<style>
  .title-logo {vertical-align:middle; margin-right:.35rem; object-fit:contain}
</style>
