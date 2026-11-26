<script lang="ts">
  import { onMount } from 'svelte';
  import { Search, Wallet as WalletIcon } from '@lucide/svelte';
  import { getAddress } from 'ethers/address';
  import {
    contractMethods,
    checkWalletChain,
    errorMessage,
    type Mode,
    type Wallet,
  } from '#lib/contracts/interaction.ts';
  import ContractFunction from './ContractFunction.svelte';

  let {
    address,
    abiAddress,
    abi,
    codeHash,
    genesisHash,
    proxy = false,
    mode,
    chainId,
    symbol,
  }: {
    address: string;
    abiAddress: string;
    abi: unknown[];
    codeHash: string;
    genesisHash: string;
    proxy?: boolean;
    mode: Mode;
    chainId: number;
    symbol: string;
  } = $props();
  const target = $derived({ address, abiAddress, codeHash, genesisHash, proxy, chainId });
  const methods = $derived(contractMethods(abi, mode));
  let filter = $state('');
  const visible = $derived(
    methods.filter((m) =>
      (m.signature + ' ' + m.selector).toLowerCase().includes(filter.trim().toLowerCase()),
    ),
  );
  let wallet = $state.raw<Wallet | undefined>();
  let account = $state('');
  let notice = $state('');
  let connecting = $state(false);
  let from = $state('');
  function injected() {
    return (window as Window & { ethereum?: Wallet }).ethereum;
  }
  onMount(() => {
    wallet = injected();
  });
  $effect(() => {
    const active = wallet;
    function changed() {
      account = '';
      notice = 'Wallet connection changed. Connect again to continue.';
    }
    const events = ['accountsChanged', 'chainChanged', 'disconnect'];
    for (const event of events) active?.on?.(event, changed);
    return () => {
      for (const event of events) active?.removeListener?.(event, changed);
    };
  });
  async function connect() {
    connecting = true;
    notice = '';
    try {
      wallet = injected();
      if (!wallet?.request)
        throw new Error('Open this page in a browser with an Ethereum-compatible wallet.');
      const accounts = await wallet.request({ method: 'eth_requestAccounts' });
      await checkWalletChain(wallet, target);
      if (!Array.isArray(accounts) || typeof accounts[0] !== 'string')
        throw new Error('Select an account in your wallet.');
      account = getAddress(accounts[0]);
      notice = '';
    } catch (err) {
      account = '';
      notice = errorMessage(err);
    } finally {
      connecting = false;
    }
  }
</script>

<section
  class="explorer-card interaction"
  aria-label={mode === 'read' ? 'Read contract functions' : 'Write contract functions'}
>
  <header>
    {#if mode === 'write'}
      {#if account}<span class="connected">
          <i></i><a href={'/address/' + account} title={account}>
            {account.slice(0, 8)}…{account.slice(-6)}
          </a>
        </span>
      {:else}<button class="connect" onclick={connect} disabled={connecting}>
          <WalletIcon size={15} />
          {connecting ? 'Connecting…' : 'Connect to Web3'}
        </button>{/if}
    {:else}
      <label class="caller">
        From address <input
          placeholder="Optional · 0x…"
          bind:value={from}
          spellcheck="false"
          autocomplete="off"
        />
      </label>
    {/if}
    <label class="search">
      <Search size={15} /><input
        type="search"
        aria-label="Search functions"
        placeholder="Search functions"
        bind:value={filter}
      />
    </label>
  </header>
  {#if mode === 'write' && notice}<p class="notice" role="status">{notice}</p>{/if}
  {#if proxy}<p class="proxy">
      Calls target <a class="explorer-code" href={'/address/' + address}>{address}</a> using the
      <a href={'/contractsVerified/' + abiAddress}>implementation ABI</a>.
    </p>{/if}
  <div class="methods">
    {#each methods as method, index (address + abiAddress + codeHash + mode + method.signature)}
      <div hidden={!visible.includes(method)}>
        <ContractFunction
          {method}
          {abi}
          {mode}
          {target}
          {wallet}
          {account}
          {from}
          {symbol}
          number={index + 1}
        />
      </div>
    {/each}
    {#if !visible.length}<p class="empty">
        {methods.length
          ? 'No matching functions.'
          : 'No ' + (mode === 'read' ? 'readable' : 'writable') + ' functions in this ABI.'}
      </p>{/if}
  </div>
</section>

<style>
  .interaction {
    padding: 1.1rem 1.2rem;
    margin-top: 0.8rem;
  }
  header,
  .connect,
  .connected,
  .search,
  .caller {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }
  header {
    justify-content: space-between;
    flex-wrap: wrap;
    margin-bottom: 1rem;
  }
  button,
  input {
    font: inherit;
  }
  .connect,
  .connected,
  .search,
  input {
    border-radius: 0.45rem;
  }
  .connect,
  .connected {
    border: 1px solid var(--line);
    padding: 0.4rem 0.7rem;
    background: var(--panel);
    font-size: 0.8rem;
    font-weight: 550;
    color: var(--ink);
  }
  .connect {
    cursor: pointer;
  }
  .connect:disabled {
    cursor: wait;
  }
  .connected i {
    width: 0.48rem;
    height: 0.48rem;
    background: var(--green);
    border-radius: 50%;
  }
  .search,
  .caller {
    font-size: 0.8rem;
    color: var(--muted);
  }
  .caller input,
  .search {
    border: 1px solid var(--line);
    padding: 0.42rem 0.6rem;
    background: var(--panel);
  }
  input {
    color: var(--ink);
    min-width: 0;
  }
  .caller input {
    width: 10rem;
  }
  .search input {
    border: 0;
    background: transparent;
    max-width: 11rem;
    width: 100%;
  }
  .search:focus-within {
    outline: 2px solid var(--primary);
  }
  .search input:focus-visible {
    outline: 0;
  }
  .methods {
    display: grid;
    gap: 0.5rem;
  }
  .notice,
  .proxy,
  .empty {
    font-size: 0.85rem;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  .notice,
  .proxy {
    margin: 0 0 1rem;
  }
  .empty {
    text-align: center;
    padding: 1.5rem 0.5rem;
  }
  @media (max-width: 600px) {
    .interaction {
      padding: 0.8rem;
    }
    .search,
    .caller {
      flex: 1 1 100%;
    }
    .caller input {
      flex: 1;
    }
  }
</style>
