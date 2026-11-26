<script lang="ts">
  import { untrack } from 'svelte';
  import { page } from '$app/state';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import '#lib/more/devtools/devtools.css';
  const groups = [
    {
      name: 'Address',
      items: [
        ['transactions', 'Transactions'],
        ['internal', 'Internal Transactions'],
        ['erc20', 'Token Transfers (ERC-20)'],
        ['nft', 'NFT Transfers (ERC-721 & ERC-1155)'],
      ],
    },
    {
      name: 'Token Transfers',
      items: [
        ['token-erc20', 'ERC-20 transfers by contract or address'],
        ['token-nft', 'NFT transfers by collection, address or token ID'],
      ],
    },
    {
      name: 'Token Holders',
      items: [
        ['holders-erc20', 'Token Holders (ERC-20)'],
        ['holders-nft', 'NFT Holders (ERC-721 & ERC-1155)'],
      ],
    },
    {
      name: 'Others',
      items: [
        ['mints', 'Latest NFT Mints'],
        ['blocks', 'Produced Blocks'],
        ['verified', 'Open Source Contract Codes'],
        ['nodes', 'Node Tracker'],
        ['dex', 'DEX Tracker'],
        ['trades', 'NFT Trades'],
        ['deposits', 'Beacon Deposits'],
        ['deposits-address', 'Beacon Deposits by Address'],
        ['withdrawals', 'Beacon Withdrawals'],
        ['withdrawals-address', 'Beacon Withdrawals by Address'],
        ['vmtrace', 'Geth VM Trace'],
      ],
    },
  ];
  let address = $state(untrack(() => page.url.searchParams.get('a') ?? '')),
    kind = $state(
      untrack(() => {
        const raw = page.url.searchParams.get('type');
        if (raw === 'dextracker') return 'dex';
        return groups.some((g) => g.items.some(([key]) => key === raw)) ? raw! : 'transactions';
      }),
    ),
    range = $state('block'),
    start = $state(''),
    end = $state('');
  const globalData = $derived(
    ['mints', 'verified', 'nodes', 'dex', 'trades', 'deposits', 'withdrawals'].includes(kind),
  );
  const holders = $derived(kind.startsWith('holders-'));
  const token = $derived(kind.startsWith('token-'));
  const useRange = $derived(!holders && kind !== 'vmtrace');
  let wallet = $state(''),
    tokenId = $state('');
  let error = $state(''),
    message = $state(''),
    busy = $state(false);
  async function download() {
    error = '';
    message = '';
    busy = true;
    try {
      const q = new URLSearchParams({ address: address.trim(), kind, range });
      if (token && wallet.trim()) q.set('wallet', wallet.trim());
      if (kind === 'token-nft' && tokenId.trim()) q.set('token_id', tokenId.trim());
      if (useRange)
        for (const [key, val] of [
          ['start', start],
          ['end', end],
        ])
          if (val)
            q.set(
              key,
              range === 'date'
                ? String(Date.parse(val + (key === 'end' ? 'T23:59:59Z' : 'T00:00:00Z')) / 1000)
                : val,
            );
      const res = await fetch('/exportData/download?' + q);
      if (!res.ok)
        throw Error(
          (await res.json().catch(() => ({}))).error ?? 'The export could not be completed.',
        );
      const blob = await res.blob();
      const url = URL.createObjectURL(blob);
      const link = document.createElement('a');
      link.href = url;
      link.download = (globalData ? kind : kind + '-' + address.trim()) + '.csv';
      link.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      message = 'Your CSV is ready.';
    } catch (e) {
      error = (e as Error).message;
    } finally {
      busy = false;
    }
  }
</script>

<ToolFrame
  title="Download Data (CSV Export)"
  description="Download indexed blockchain data for a selected address, contract or block range."
>
  <section class="more-card dev-panel">
    <form
      oninput={() => {
        error = '';
        message = '';
      }}
      onsubmit={(e) => {
        e.preventDefault();
        void download();
      }}
    >
      <label>
        Select Export Type<select bind:value={kind}>
          {#each groups as group}<optgroup label={group.name}>
              {#each group.items as [value, label]}<option {value}>{label}</option>{/each}
            </optgroup>{/each}
        </select>
      </label>
      {#if !globalData}<label>
          {kind === 'vmtrace'
            ? 'Transaction Hash'
            : holders || token
              ? 'Contract Address'
              : 'Address'}<input
            required
            pattern={kind === 'vmtrace' ? '0x[0-9a-fA-F]{64}' : '0x[0-9a-fA-F]{40}'}
            placeholder="0x…"
            bind:value={address}
          />
        </label>{/if}
      {#if token}<label>
          Wallet Address (optional)<input
            pattern={'0x[0-9a-fA-F]{40}'}
            placeholder="0x…"
            bind:value={wallet}
          />
        </label>{/if}
      {#if kind === 'token-nft'}<label>
          Token ID (optional)<input pattern={'[0-9]+'} bind:value={tokenId} />
        </label>{/if}
      {#if useRange}
        <label>
          Range<select
            bind:value={range}
            onchange={() => {
              start = '';
              end = '';
            }}
          >
            <option value="block">Block Number</option><option value="date">Date (UTC)</option>
          </select>
        </label>
        <div class="field-pair">
          <label>
            From<input
              type={range === 'date' ? 'date' : 'text'}
              placeholder="First indexed block"
              value={start}
              oninput={(e) => (start = e.currentTarget.value)}
            />
          </label><label>
            To<input
              type={range === 'date' ? 'date' : 'text'}
              placeholder="Latest indexed block"
              value={end}
              oninput={(e) => (end = e.currentTarget.value)}
            />
          </label>
        </div>
      {/if}
      <small>
        {kind === 'vmtrace'
          ? 'Exports up to 1,000 execution steps when the RPC supports tracing.'
          : holders
            ? 'The largest 5,000 indexed positive balances are exported.'
            : 'The earliest 5,000 records within the selected range are exported.'}
      </small>
      <div class="dev-actions">
        <button class="more-button" disabled={busy}>{busy ? 'Preparing…' : 'Download CSV'}</button>
      </div>
    </form>
    {#if error}<p class="more-error" role="alert">{error}</p>{:else if message}<p role="status">
        {message}
      </p>{/if}
  </section>
</ToolFrame>
