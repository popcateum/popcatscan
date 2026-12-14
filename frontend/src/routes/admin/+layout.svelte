<script lang="ts">
  import type { LayoutProps } from './$types';
  import { page } from '$app/state';
  import {
    Activity,
    Archive,
    Brush,
    ChevronDown,
    ClipboardList,
    Flag,
    Gauge,
    Image,
    KeyRound,
    LogOut,
    Menu,
    Network,
    Settings2,
    ShieldCheck,
    Users,
  } from '@lucide/svelte';
  import '#lib/admin/console.css';
  let { data, children }: LayoutProps = $props();
  let expanded = $state(false);
  const menus = [
    { href: '/admin', title: 'Overview', icon: Gauge, level: 0 },
    { href: '/admin/submissions', title: 'Project submissions', icon: ClipboardList, level: 1 },
    { href: '/admin/reports', title: 'Report center', icon: Flag, level: 1 },
    { href: '/admin/proposals', title: 'Change proposals', icon: Archive, level: 2 },
    { href: '/admin/branding', title: 'Branding', icon: Brush, level: 2 },
    { href: '/admin/settings', title: 'Chain & policies', icon: Settings2, level: 2 },
    { href: '/admin/tokens', title: 'Token images', icon: Image, level: 2 },
    { href: '/admin/ai', title: 'AI connections', icon: Network, level: 2 },
    { href: '/admin/team', title: 'Administrators', icon: Users, level: 2 },
    { href: '/admin/audit', title: 'Activity log', icon: Activity, level: 2 },
  ];
  const rank = $derived(data.staff?.role === 'owner' ? 2 : data.staff?.role === 'reviewer' ? 1 : 0);
  const authPage = $derived(['/admin/login', '/admin/setup'].includes(page.url.pathname));
</script>

<svelte:head><meta name="robots" content="noindex, nofollow" /></svelte:head>
{#if authPage || !data.staff}
  <div class="adm-container auth-wrap">{@render children()}</div>
{:else}
  <div class="container adm-container">
    <div class="adm-top">
      <div><ShieldCheck size={19} /> <strong>Administration</strong></div>
      <a href="/">View explorer ↗</a>
    </div>
    <div class="adm-shell">
      <aside class="adm-side">
        <button class="adm-mobile" aria-expanded={expanded} onclick={() => (expanded = !expanded)}>
          <Menu size={16} /> Administration menu <ChevronDown size={15} />
        </button>
        <nav aria-label="Administration" class:expanded>
          {#each menus.filter((m) => m.level <= rank) as item}
            <a
              href={item.href}
              aria-current={(
                item.href === '/admin'
                  ? page.url.pathname === item.href
                  : page.url.pathname.startsWith(item.href)
              )
                ? 'page'
                : undefined}
              onclick={() => (expanded = false)}
            >
              <item.icon size={16} />{item.title}
            </a>
          {/each}
          <div class="adm-account">
            <KeyRound size={15} /><span>{data.staff.login}<small>{data.staff.role}</small></span>
            <form action="/admin/logout" method="POST">
              <button aria-label="Sign out" title="Sign out"><LogOut size={15} /></button>
            </form>
          </div>
        </nav>
      </aside>
      <div class="adm-content">{@render children()}</div>
    </div>
  </div>
{/if}
