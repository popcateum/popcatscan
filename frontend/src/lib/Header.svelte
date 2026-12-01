<script lang="ts">
  import { page } from '$app/state';
  import { afterNavigate } from '$app/navigation';
  import { onMount } from 'svelte';
  import {
    Sun,
    Moon,
    SunMoon,
    ChevronDown,
    Fuel,
    Menu,
    X,
    Network,
    Check,
    CodeXml,
    Monitor,
    ExternalLink,
  } from '@lucide/svelte';
  import { moreMenu } from './more/menu';
  import Brand from './Brand.svelte';
  import Ether from './Ether.svelte';
  import Search from './Search.svelte';
  import { gasPrice, usd } from './format';
  import { currencySymbol, DEFAULT_HEADER_TITLE } from './network';
  const symbol = $derived(currencySymbol());
  import type { LayoutData } from '../routes/$types';
  let { data }: { data: LayoutData } = $props();
  let menu = $state(''),
    mobile = $state(false),
    openedByHover = false;
  let header: HTMLElement,
    strip: HTMLElement,
    trigger: HTMLElement | null = null;
  const home = $derived(page.url.pathname === '/');
  const themes = [
    { value: 'light', label: 'Light', icon: Sun },
    { value: 'dim', label: 'Dim', icon: SunMoon },
    { value: 'dark', label: 'Dark', icon: Moon },
    { value: 'auto', label: 'Auto (System)', icon: Monitor },
  ] as const;
  type Theme = (typeof themes)[number]['value'];
  let mode = $state<Theme>('light');
  const activeTheme = $derived(themes.find((t) => t.value === mode) ?? themes[0]);
  const groups = [
    {
      label: 'Blockchain',
      sections: [
        [
          ['Transactions', '/txs'],
          ['Pending Transactions', '/txsPending'],
          ['Contract Internal Transactions', '/txsInternal'],
          ['Cross-Chain Transactions', '/txCrossChain'],
          ['Beacon Deposits', '/txsBeaconDeposit'],
          ['Beacon Withdrawals', '/txsBeaconWithdrawal'],
          ['View Blobs', '/txsBlobs'],
          ['AA Transactions', '/txsAA'],
          ['EIP-7702 Authorizations', '/txnAuthList', 'Beta'],
        ],
        [
          ['View Blocks', '/blocks'],
          ['Forked Blocks (Reorgs)', '/blocks_forked'],
          ['Uncles', '/uncles'],
        ],
        [
          ['Top Accounts', '/accounts'],
          ['Verified Contracts', '/contractsVerified'],
        ],
      ],
    },
    {
      label: 'Tokens',
      sections: [
        [
          ['Top Tokens (ERC-20)', '/tokens'],
          ['Token Transfers (ERC-20)', '/tokentxns'],
          ['Token Flow Visualizer', '/tokenflow'],
        ],
      ],
    },
    {
      label: 'NFTs',
      sections: [
        [
          ['Top NFTs', '/nft-top-contracts'],
          ['Top Mints', '/nft-top-mints'],
          ['Latest Trades', '/nft-trades'],
          ['Latest Transfers', '/nft-transfers'],
          ['Latest Mints', '/nft-latest-mints'],
        ],
      ],
    },
    {
      label: 'Resources',
      sections: [
        [
          ['Charts & Stats', '/charts'],
          ['Top Statistics', '/topstat'],
          ['Leaderboard', '/leaderboard'],
          ['Directory', '/directory'],
          ['Newsletter', '/newsletter'],
          ['Knowledge Base', '/knowledge-base'],
        ],
      ],
    },
    {
      label: 'More',
      sections: moreMenu.map((group) => group.items.map((item) => [item.label, item.href])),
    },
  ];
  function inGroup(label: string, sections: string[][][], path: string) {
    if (label === 'Blockchain' && /^\/(block|tx|address)\//.test(path)) return true;
    if (label === 'Tokens' && path.startsWith('/token/')) return true;
    return sections.some((items) =>
      items.some(([, href]) => path === href || path.startsWith(href + '/')),
    );
  }

  function applyTheme(value: Theme) {
    mode = value;
    document.documentElement.dataset.theme =
      value === 'auto'
        ? matchMedia('(prefers-color-scheme: dark)').matches
          ? 'dark'
          : 'light'
        : value;
  }
  onMount(() => {
    try {
      const saved = localStorage.getItem('popcatscan-theme');
      applyTheme(themes.find((t) => t.value === saved)?.value ?? 'light');
    } catch {}
    const system = matchMedia('(prefers-color-scheme: dark)');
    const update = () => {
      if (mode === 'auto') applyTheme('auto');
    };
    system.addEventListener('change', update);
    return () => system.removeEventListener('change', update);
  });
  afterNavigate(() => {
    menu = '';
    mobile = false;
    openedByHover = false;
  });
  function choose(value: Theme) {
    applyTheme(value);
    try {
      localStorage.setItem('popcatscan-theme', value);
    } catch {}
    menu = '';
    trigger?.focus();
  }
  function toggle(name: string, event: MouseEvent) {
    trigger = event.currentTarget as HTMLElement;
    menu = menu === name && !openedByHover ? '' : name;
    openedByHover = false;
  }
  function hover(name: string, e: PointerEvent) {
    if (e.pointerType !== 'mouse' || !matchMedia('(min-width:992px) and (hover:hover)').matches)
      return;
    menu = name;
    openedByHover = true;
  }
  function close(e: MouseEvent) {
    if (!e.composedPath().includes(header) && !e.composedPath().includes(strip)) {
      menu = '';
      mobile = false;
    }
  }
  function escape(e: KeyboardEvent) {
    if (e.key !== 'Escape') return;
    if (menu && !openedByHover) trigger?.focus();
    menu = '';
    mobile = false;
    openedByHover = false;
  }
</script>

<svelte:window onclick={close} onkeydown={escape} />
{#snippet appearance(name: string)}
  <div class="anchored">
    <button
      class="tool"
      title="Theme"
      aria-label="Choose color theme"
      aria-expanded={menu === name}
      onclick={(e) => toggle(name, e)}
    >
      <activeTheme.icon size={16} />
    </button>
    {#if menu === name}
      <div class="popover utility-pop theme-options" role="group" aria-label="Color theme">
        {#each themes as t}
          <button aria-pressed={mode === t.value} onclick={() => choose(t.value)}>
            <t.icon size={15} />{t.label}{#if mode === t.value}<Check size={13} />{/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>
{/snippet}
{#snippet network(name: string)}
  <div class="anchored">
    <button
      class="tool"
      title={data.chainName}
      aria-label={'Network details for ' + data.chainName}
      aria-expanded={menu === name}
      onclick={(e) => toggle(name, e)}
    >
      {#if data.branding?.chainLogo}<img src={data.branding.chainLogo} width="19" height="19" alt="" />{:else if data.overview?.chainId === 1}<Ether size={17} />{:else}<Network size={16} />{/if}
    </button>
    {#if menu === name}
      <div class="popover utility-pop network-info">
        <small>Connected network</small><strong>{data.chainName} <Check size={14} /></strong>
        <span>Chain ID {data.overview?.chainId ?? '—'}</span>
      </div>
    {/if}
  </div>
{/snippet}
<div class="strip" class:home bind:this={strip}>
  <div class="container utility">
    <div class="pricing">
      {#if data.overview?.chainId === 1}
        <span>
          {symbol} Price: <span class="blue">{data.market ? usd(data.market.usd) : '—'}</span>
          {#if data.market?.usd_24h_change != null}<span
              class="change"
              class:up={data.market.usd_24h_change >= 0}
            >
              ({data.market.usd_24h_change >= 0 ? '+' : ''}{data.market.usd_24h_change.toFixed(2)}%)
            </span>{/if}
        </span>
      {/if}
      <a class="gas" href="/gastracker" title="Gas Tracker">
        <Fuel size={13} /> Gas:
        <span class="blue">{gasPrice(data.overview?.gasPriceGwei)} Gwei</span>
      </a>
    </div>
    <div class="utilities">
      {#if !home}<Search compact />{/if}
      <div class="desktop-tools">{@render appearance('theme')}{@render network('network')}</div>
    </div>
  </div>
</div>
<header bind:this={header}>
  <div class="container nav">
    <div class="brand-group">
      <Brand
        name={data.branding?.headerTitle || DEFAULT_HEADER_TITLE}
        src={data.branding?.siteLogo || '/brand.svg'}
      />
      {#if data.overview?.dataMode === 'demo'}<span
          class="dataset"
          title="Generated sample blocks and transactions"
        >
          Demo data
        </span>
      {:else if !data.overview}<span class="dataset">API offline</span>{/if}
    </div>
    <div class="mobile-tools">
      {@render appearance('mobile-theme')}{@render network('mobile-network')}
      <button
        class="tool"
        aria-label="Toggle navigation"
        aria-expanded={mobile}
        onclick={() => {
          mobile = !mobile;
          menu = '';
        }}
      >
        {#if mobile}<X size={19} />{:else}<Menu size={19} />{/if}
      </button>
    </div>
    <nav class:opened={mobile} aria-label="Main navigation">
      <a aria-current={home ? 'page' : undefined} href="/">Home</a>
      {#each groups as group (group.label)}
        <div
          class="anchored nav-group"
          class:mega-group={group.label === 'More'}
          role="group"
          aria-label={group.label}
          onpointerenter={(e) => hover(group.label, e)}
          onpointerleave={() => {
            if (openedByHover && menu === group.label) menu = '';
          }}
          onfocusout={(e) => {
            if (
              !openedByHover &&
              menu === group.label &&
              !(e.currentTarget as HTMLElement).contains(e.relatedTarget as Node | null)
            )
              menu = '';
          }}
        >
          <button
            aria-expanded={menu === group.label}
            class:active={inGroup(group.label, group.sections, page.url.pathname)}
            onclick={(e) => toggle(group.label, e)}
          >
            {group.label}<ChevronDown size={12} />
          </button>
          {#if menu === group.label}
            {#if group.label === 'More'}
              <div class="popover nav-pop mega-pop">
                {#each moreMenu as section}
                  <section aria-label={section.title}>
                    <h2>{section.title}</h2>
                    {#each section.items as item}
                      {@const external = item.href.startsWith('https://')}
                      <a
                        href={item.href}
                        target={external ? '_blank' : undefined}
                        rel={external ? 'noopener noreferrer' : undefined}
                        aria-current={page.url.pathname === item.href ? 'page' : undefined}
                      >
                        <item.icon size={15} strokeWidth={1.6} />
                        {item.label}
                        {#if item.badge}<small class="badge">{item.badge}</small>{/if}
                        {#if external}<ExternalLink size={11} />{/if}
                      </a>
                    {/each}
                  </section>
                {/each}
              </div>
            {:else}
              <div class="popover nav-pop">
                {#each group.sections as items, i}
                  {#if i > 0}<hr />{/if}
                  {#each items as [label, href, badge]}
                    <a {href} aria-current={page.url.pathname === href ? 'page' : undefined}>
                      {label}{#if badge}<small class="badge">{badge}</small>{/if}
                    </a>
                  {/each}
                {/each}
              </div>
            {/if}
          {/if}
        </div>
      {/each}
      <span class="split"></span><a
        href="/api-docs"
        aria-current={page.url.pathname === '/api-docs' ? 'page' : undefined}
      >
        <CodeXml size={15} /> API Docs
      </a>
    </nav>
  </div>
</header>

<style>
  header,
  .strip {
    color: var(--ink);
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }
  header {
    position: relative;
    z-index: 30;
    box-shadow: 0 1px 3px #10182006;
  }
  .strip {
    position: sticky;
    top: 0;
    z-index: 40;
  }
  .utility,
  .utilities,
  .desktop-tools,
  .pricing,
  .gas,
  .brand-group,
  .nav,
  nav,
  nav > a,
  .nav-group > button,
  .network-info strong {
    display: flex;
    align-items: center;
  }
  .utility,
  .nav {
    justify-content: space-between;
    height: 54px;
  }
  .utility {
    gap: 12px;
  }
  .utilities {
    gap: 8px;
    justify-content: flex-end;
    width: min(50%, 640px);
  }
  .desktop-tools,
  .mobile-tools {
    gap: 8px;
  }
  .pricing {
    gap: 16px;
    font-size: 0.805rem;
    color: var(--muted);
    white-space: nowrap;
  }
  .blue,
  .active,
  nav [aria-current='page'] {
    color: var(--blue);
  }
  .change {
    color: var(--red);
  }
  .up {
    color: var(--green);
  }
  a.gas {
    gap: 4px;
    color: var(--muted);
    text-decoration: none;
  }
  .tool {
    width: 38px;
    height: 38px;
    display: grid;
    place-items: center;
    border: 1px solid var(--line);
    border-radius: 8px;
    color: var(--ink);
    background: var(--panel);
  }
  .tool[aria-expanded='true'],
  .tool:hover {
    background: var(--tint);
    color: var(--blue);
  }
  .anchored {
    position: relative;
  }
  .popover {
    position: absolute;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 9px;
    box-shadow: 0 0.5rem 1.5rem #1024371a;
    z-index: 50;
  }
  .utility-pop {
    right: 0;
    top: calc(100% + 4px);
  }
  .theme-options,
  .nav-pop {
    padding: 6px;
  }
  .theme-options button,
  .nav-pop a {
    display: flex;
    gap: 9px;
    align-items: center;
    white-space: nowrap;
    padding: 7px 12px;
    border-radius: 5px;
    background: transparent;
    color: var(--ink);
    border: 0;
    font-size: 0.88rem;
    text-decoration: none;
  }
  .theme-options button {
    width: 100%;
    text-align: left;
    min-width: 150px;
  }
  .theme-options button:hover,
  .nav-pop a:hover,
  .nav-pop [aria-current='page'],
  .theme-options [aria-pressed='true'] {
    color: var(--blue);
    background: var(--tint);
  }
  .theme-options button :global(svg:last-child:not(:first-child)) {
    margin-left: auto;
  }
  .network-info {
    min-width: 190px;
    padding: 12px 16px;
  }
  .network-info small,
  .network-info span {
    font-size: 0.78rem;
    color: var(--muted);
  }
  .network-info strong {
    font-weight: 500;
    gap: 10px;
    margin: 4px 0;
  }
  .network-info strong :global(svg) {
    color: var(--green);
  }
  .brand-group {
    gap: 9px;
    min-width: 0;
  }
  .nav {
    column-gap: 12px;
  }
  .mobile-tools,
  .nav nav,
  .dataset {
    flex-shrink: 0;
  }
  .dataset,
  .badge {
    font-size: 0.68rem;
    line-height: 1.5;
    padding: 1px 5px;
    background: var(--tint);
    border: 1px solid var(--line);
    border-radius: 4px;
    color: var(--muted);
  }
  nav,
  .nav-group {
    height: 100%;
  }
  nav > a,
  .nav-group > button {
    height: 100%;
    gap: 5px;
    padding: 0 12px;
    color: var(--ink);
    white-space: nowrap;
    text-decoration: none;
    font: inherit;
    font-weight: 400;
    background: none;
    border: 0;
  }
  nav > a:hover,
  .nav-group > button:hover,
  .nav-group > button.active {
    color: var(--blue);
  }
  nav > a:last-child {
    padding-right: 0;
  }
  .split {
    height: 18px;
    width: 1px;
    background: var(--line);
    margin: 0 3px;
  }
  .nav-pop {
    top: 100%;
    left: 0;
    border: 0;
    border-top: 3px solid var(--primary);
    border-radius: 0 0 0.5rem 0.5rem;
    min-width: 215px;
    max-height: calc(100dvh - 112px);
    overflow-y: auto;
  }
  .nav-group:last-of-type .nav-pop {
    left: auto;
    right: 0;
  }
  .nav-pop hr {
    border: 0;
    border-top: 1px solid var(--line);
    margin: 5px 0;
  }
  .badge {
    color: var(--blue);
  }
  .mobile-tools {
    display: none;
  }
  .mega-pop h2 {
    margin: 0 0 7px;
    padding: 0 12px;
    color: var(--ink);
    font-size: 0.91rem;
    font-weight: 600;
  }
  .mega-pop a :global(svg) {
    flex: none;
    color: var(--muted);
  }
  @media (min-width: 992px) {
    .nav {
      position: relative;
    }
    .mega-group {
      position: static;
    }
    .nav-group.mega-group .mega-pop {
      display: grid;
      grid-template-columns: repeat(4, minmax(0, 1fr));
      width: calc(100% + 8px);
      left: -4px;
      right: -4px;
      padding: 28px 8px;
      column-gap: 24px;
    }
    .mega-pop section {
      min-width: 0;
    }
    .mega-pop h2 {
      font-size: 14.5px;
      line-height: 1.2;
      font-weight: 500;
      margin-bottom: 12px;
    }
    .mega-pop a {
      white-space: normal;
      gap: 7px;
      padding-block: 6px;
      font-size: 13.125px;
      line-height: 1.5;
    }
    .mega-pop a + a {
      margin-top: 4px;
    }
  }
  @media (max-width: 991px) {
    .mega-pop section {
      padding-block: 5px;
    }
    .home .utilities,
    .desktop-tools {
      display: none;
    }
    .mobile-tools {
      display: flex;
      align-items: center;
    }
    .mobile-tools .tool {
      width: 33px;
      height: 33px;
    }
    .nav nav {
      display: none;
    }
    .nav nav.opened {
      display: flex;
      position: absolute;
      left: 0;
      right: 0;
      top: 100%;
      height: auto;
      max-height: calc(100dvh - 118px);
      overflow: auto;
      padding: 8px max(12px, calc((100% - 1360px) / 2)) 14px;
      border-bottom: 1px solid var(--line);
      background: var(--panel);
      align-items: stretch;
      flex-direction: column;
      box-shadow: var(--shadow);
    }
    nav > a,
    .nav-group > button {
      width: 100%;
      height: auto;
      padding: 9px 8px;
    }
    .nav-group > button {
      justify-content: space-between;
    }
    .nav-pop {
      position: static;
      max-height: none;
      box-shadow: none;
      border: 0;
      border-left: 1px solid var(--line);
      border-radius: 0;
      margin: 0 0 4px 12px;
    }
    .split {
      display: none;
    }
    .utilities {
      width: 65%;
    }
  }
  @media (max-width: 767px) {
    .strip:not(.home) .pricing {
      display: none;
    }
    .pricing {
      flex-wrap: wrap;
      gap: 0 12px;
    }
    .utilities {
      width: 100%;
    }
    .mobile-tools {
      gap: 4px;
    }
  }
  @media (max-width: 359px) {
    .brand-group {
      gap: 4px;
    }
    .brand-group :global(.brand) {
      font-size: 1.25rem;
      gap: 5px;
    }
  }
</style>
