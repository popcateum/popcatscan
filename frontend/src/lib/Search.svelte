<script lang="ts">
  import { systemSearch } from './protocol-address.ts';
  import { isPnsQuery, supportsPns } from './pns.ts';
  import { popcateum } from './design.ts';
  import PixelIcon from './PixelIcon.svelte';
  import { onMount, tick } from 'svelte';
  import { afterNavigate, goto } from '$app/navigation';
  import { page } from '$app/state';
  import { ArrowUpRight, Search as SearchIcon, X } from '@lucide/svelte';
  type Match = { name: string; detail: string; href: string; logo?: string; pns?: boolean };
  let {
    initial = '',
    focusOnMount = false,
    compact = false,
  }: {
    initial?: string;
    focusOnMount?: boolean;
    compact?: boolean;
  } = $props();
  let field: HTMLInputElement;
  let root: HTMLDivElement;
  let term = $state('');
  let category = $state('all');
  let focused = $state(false);
  let selected = $state(-1);
  let tokens = $state<Match[]>([]);
  const id = $props.id();
  const query = $derived(term.trim());
  const pnsEnabled = $derived(supportsPns(page.data.overview));
  const results = $derived.by((): Match[] => {
    if (!query) return [];
    const exact: Match[] = [];
    const system = systemSearch(query, category, page.data.overview?.chainId);
    if (system) exact.push(system);
    else if ((category === 'all' || category === 'address') && /^0x[\da-f]{40}$/i.test(query))
      exact.push({ name: query, detail: 'Address', href: '/address/' + query.toLowerCase() });
    if ((category === 'all' || category === 'block') && /^\d{1,16}$/.test(query))
      exact.push({ name: 'Block #' + query, detail: 'Block', href: '/block/' + query });
    return [
      ...exact,
      ...tokens.filter((match) => match.href !== system?.href),
      {
        name: 'Search for “' + query + '”',
        detail: 'All matching results',
        href: '/search?' + new URLSearchParams({ q: query, type: category }),
      },
    ];
  });
  const expanded = $derived(focused && query.length > 0);
  onMount(() => {
    term = initial;
    if (focusOnMount) field.focus();
  });
  afterNavigate(() => {
    focused = false;
    selected = -1;
    if (compact) term = '';
  });
  $effect(() => {
    const text = query;
    const kind = category;
    const pns = pnsEnabled && isPnsQuery(text) && (kind === 'address' || kind === 'all');
    tokens = [];
    selected = -1;
    if (
      !focused ||
      (!pns && (!['all', 'token'].includes(kind) || text.length < 2 || /^(?:0x|\d+$)/i.test(text)))
    )
      return;
    const controller = new AbortController();
    const timer = setTimeout(async () => {
      try {
        const reply = await fetch('/search/suggestions?' + new URLSearchParams({ q: text, type: kind }), {
          signal: controller.signal,
        });
        if (reply.ok) {
          const matches: Match[] = await reply.json();
          if (!controller.signal.aborted) tokens = matches;
        }
      } catch {
        /* Search submission remains available independently. */
      }
    }, 220);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  });
  function shortcut(event: KeyboardEvent) {
    const el = event.target as HTMLElement;
    if (
      event.key === '/' &&
      !event.ctrlKey &&
      !event.metaKey &&
      !event.altKey &&
      !el.isContentEditable &&
      !['INPUT', 'TEXTAREA', 'SELECT'].includes(el.tagName) &&
      !document.querySelector('dialog[open]') &&
      (compact ? page.url.pathname !== '/' : page.url.pathname === '/')
    ) {
      event.preventDefault();
      field.focus();
    }
  }
  function keys(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      focused = false;
      selected = -1;
    }
    if (!expanded) return;
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      selected =
        (selected + (event.key === 'ArrowDown' ? 1 : selected < 0 ? 0 : -1) + results.length) %
        results.length;
      tick().then(() =>
        document.getElementById(id + '-' + selected)?.scrollIntoView({ block: 'nearest' }),
      );
    } else if (event.key === 'Enter' && selected >= 0 && results[selected]) {
      event.preventDefault();
      void goto(results[selected].href);
    }
  }
</script>

<svelte:window onkeydown={shortcut} />
<div
  class="search-shell"
  class:compact
  bind:this={root}
  onfocusout={(e) => {
    if (!root.contains(e.relatedTarget as Node | null)) focused = false;
  }}
>
  <form action="/search" method="GET" class="search" role="search">
    {#if compact}
      {#if popcateum}<PixelIcon name="search" size={18} />
      {:else}<SearchIcon class="magnifier" size={16} aria-hidden="true" />{/if}
    {:else}
      <select name="type" aria-label="Search category" bind:value={category}>
        <option value="all">All Filters</option><option value="address">Addresses</option><option
          value="tx"
        >
          Transactions
        </option><option value="block">Blocks</option><option value="token">
          Tokens &amp; NFTs
        </option>
      </select>
    {/if}
    <input
      aria-label={pnsEnabled ? 'Search by address, PNS name, transaction hash, block or token' : 'Search by address, transaction hash, block or token'}
      name="q"
      role="combobox"
      aria-autocomplete="list"
      aria-expanded={expanded}
      aria-controls={expanded ? id : undefined}
      aria-activedescendant={expanded && selected >= 0 ? id + '-' + selected : undefined}
      bind:this={field}
      bind:value={term}
      onfocus={() => (focused = true)}
      oninput={() => (focused = true)}
      onkeydown={keys}
      required
      maxlength={pnsEnabled ? 254 : 100}
      spellcheck="false"
      autocomplete="off"
      placeholder={pnsEnabled
        ? (compact ? 'Address or PNS name' : 'Address, PNS name, hash, block, token')
        : popcateum
        ? (compact ? 'Search explorer' : 'Address, hash, block, token')
        : 'Search by Address / Txn Hash / Block / Token'}
    />
    {#if term}<button
        class="clear"
        type="button"
        aria-label="Clear search"
        onclick={() => {
          term = '';
          field.focus();
        }}
      >
        <X size={15} />
      </button>{/if}
    {#if compact}
      <button class="enter" type="submit" title="Search explorer" aria-label="Search explorer">
        <kbd>{focused ? '↵' : '/'}</kbd>
      </button>
    {:else}<button class="submit bevel" type="submit" aria-label="Search explorer">
        {#if popcateum}<PixelIcon name="search" size={23} />{:else}<SearchIcon size={16} />{/if}
      </button>{/if}
  </form>
  {#if expanded}
    <ul class="suggestions window" role="listbox" {id} aria-label="Search suggestions">
      {#each results as result, i (result.href)}
        <li role="option" id={id + '-' + i} aria-selected={selected === i}>
          <a class:pns-match={result.pns} href={result.href} tabindex="-1" onpointerdown={(e) => e.preventDefault()}>
            {#if result.logo}<img src={result.logo} alt="" width="20" height="20" />{/if}
            <span>{result.name}</span><small>{result.detail}</small><ArrowUpRight size={13} />
          </a>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .search-shell {
    width: 100%;
    position: relative;
    color: var(--ink);
    text-align: left;
  }
  .search {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 5px;
    background: var(--panel);
  }
  select {
    flex: none;
    border: 0;
    color: var(--ink);
    background-color: var(--panel);
    font-size: 0.875rem;
  }
  input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--ink);
  }
  input::placeholder {
    color: var(--muted);
  }
  button {
    display: grid;
    place-items: center;
  }
  .submit {
    align-self: stretch;
  }
  .compact .search {
    padding: 4px 9px 4px 12px;
  }
  .compact input {
    font-size: 0.875rem;
  }
  kbd {
    border: 1px solid var(--line);
  }
  .suggestions {
    position: absolute;
    z-index: 70;
    inset-inline: 0;
    margin: 0;
    list-style: none;
    max-height: 15rem;
    overflow-y: auto;
    background: var(--panel);
  }
  .suggestions a {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.86rem;
    text-decoration: none;
    color: var(--ink);
  }
  .suggestions span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    flex: 1;
  }
  .suggestions small {
    font-size: 0.72rem;
    white-space: nowrap;
  }
  .suggestions a.pns-match {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 3px 8px;
  }
  .pns-match span, .pns-match small {
    grid-column: 1;
    overflow-wrap: anywhere;
    white-space: normal;
  }
  .pns-match :global(svg) {
    grid-column: 2;
    grid-row: 1 / 3;
  }

  :global(:where([data-design='classic'])) {
    .search {
      border: 1px solid var(--line);
      border-radius: 8px;
      height: 46px;
    }
    .search:focus-within {
      border-color: var(--primary);
      box-shadow: 0 0 0 3px rgb(7 132 195 / 12%);
    }
    select {
      border-right: 1px solid var(--line);
      padding: 2px 10px;
      font-weight: 500;
    }
    input {
      padding: 5px 0.4rem;
      font-size: 0.9375rem;
    }
    input:focus-visible {
      outline: 0;
    }
    button {
      background: transparent;
      color: var(--muted);
      border: 0;
    }
    .submit {
      border-radius: 6px;
      width: 39px;
      background: var(--primary);
      color: #fff;
    }
    .submit:hover {
      filter: brightness(0.92);
    }
    .compact .search {
      height: 38px;
      background: var(--tint);
    }
    .compact .search:focus-within {
      background: var(--panel);
    }
    .compact :global(.magnifier) {
      color: var(--muted);
      flex: none;
    }
    .enter {
      padding: 0;
    }
    kbd {
      font:
        0.8rem ui-monospace,
        monospace;
      min-width: 19px;
      border-radius: 4px;
      background: var(--panel);
      padding: 0 3px;
    }
    .suggestions {
      top: calc(100% + 3px);
      padding: 5px;
      border: 1px solid var(--line);
      border-radius: 8px;
      box-shadow: 0 6px 18px #1024371a;
    }
    .suggestions a {
      padding: 8px 9px;
      border-radius: 5px;
    }
    .suggestions small {
      color: var(--muted);
    }
    .suggestions li[aria-selected='true'] a,
    .suggestions a:hover {
      background: var(--tint);
      color: var(--blue);
    }
    @media (max-width: 575px) {
      select {
        display: none;
      }
      .search {
        gap: 1px;
      }
      .compact .search {
        padding-left: 8px;
      }
      .compact input {
        font-size: 0.8rem;
      }
    }
  }

  :global(:where([data-design='popcateum'])) {
    .search-shell {
      container-type: inline-size;
    }
    .search {
      border: 3px solid;
      border-color: var(--inset-edge);
      height: 3.6rem;
      box-shadow: 4px 4px var(--shade);
    }
    .search:focus-within {
      outline: 2px solid #ff8b2b;
      outline-offset: 2px;
    }
    select {
      border-right: 1px dashed var(--edge-mid);
      padding: 6px 10px;
    }
    input {
      padding: 5px 0.5rem;
      font-size: 0.96rem;
      text-overflow: ellipsis;
    }
    input::placeholder {
      opacity: 1;
    }
    .enter,
    .clear {
      background: transparent;
      color: var(--muted);
      border: 0;
      padding: 0;
    }
    .submit {
      flex: none;
      width: 3.4rem;
      margin: 0 2px 2px 0;
      background: var(--mint);
      color: var(--navy);
    }
    .compact .search {
      height: 2.5rem;
      border-width: 2px;
      box-shadow: none;
    }
    kbd {
      font: 0.8rem var(--mono);
      min-width: 21px;
      background: var(--tint);
      padding: 1px 3px;
    }
    .suggestions {
      top: calc(100% + 6px);
    }
    .suggestions a {
      padding: 9px;
    }
    .suggestions li[aria-selected='true'] a,
    .suggestions a:hover {
      background: var(--titlebar);
      color: white;
    }
    @container (max-width: 32rem) {
      select {
        font-size: 0.78rem;
        max-width: 8rem;
        padding-left: 4px;
      }
      .search {
        height: 3.25rem;
        gap: 3px;
      }
      .submit {
        width: 2.7rem;
      }
      .compact .search {
        padding-left: 8px;
      }
      input,
      .compact input {
        padding-inline: 4px;
        font-size: 0.8rem;
      }
      input:focus,
      .compact input:focus {
        font-size: 1rem;
      }
    }
    @container (max-width: 25rem) {
      select {
        display: none;
      }
    }
  }
</style>
