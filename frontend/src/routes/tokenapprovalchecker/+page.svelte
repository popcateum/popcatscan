<script lang="ts">
  import type { PageData } from './$types';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import Results from '#lib/more/services/Results.svelte';
  import { checkWalletChain, errorMessage, type Wallet } from '#lib/contracts/interaction.ts';
  import type { Approval } from '#lib/more/services/types.ts';
  import { Interface } from 'ethers/abi';
  import { getAddress } from 'ethers/address';
  import { toQuantity } from 'ethers/utils';
  import { assetUnits } from '#lib/assets/format.ts';
  import { short, age } from '#lib/format.ts';
  import { datetime } from '#lib/detail/format.ts';
  import { afterNavigate, goto } from '$app/navigation';
  let { data }: { data: PageData } = $props();
  let notice = $state(''),
    busy = $state(false),
    txHash = $state(''),
    account = $state(''),
    selected = $state<Approval | null>(null);
  const zero = '0x0000000000000000000000000000000000000000';
  const iface = new Interface([
    'function approve(address,uint256)',
    'function setApprovalForAll(address,bool)',
    'function allowance(address,address) view returns(uint256)',
    'function isApprovedForAll(address,address) view returns(bool)',
    'function ownerOf(uint256) view returns(address)',
    'function getApproved(uint256) view returns(address)',
  ]);
  afterNavigate(() => {
    selected = null;
    notice = '';
    txHash = '';
  });
  function provider() {
    const p = (window as Window & { ethereum?: Wallet }).ethereum;
    if (!p?.request) throw new Error('Open this page in a wallet-enabled browser.');
    return p;
  }
  async function connect() {
    busy = true;
    notice = '';
    try {
      const accounts = await provider().request({ method: 'eth_requestAccounts' });
      if (!Array.isArray(accounts) || !accounts[0])
        throw new Error('Select an account in your wallet.');
      account = getAddress(accounts[0]);
      await goto('/tokenapprovalchecker?owner=' + account);
    } catch (e) {
      notice = errorMessage(e);
    } finally {
      busy = false;
    }
  }
  async function revoke(row: Approval) {
    if (!data.result || busy) return;
    busy = true;
    notice = '';
    txHash = '';
    try {
      const wallet = provider(),
        owner = getAddress(data.owner),
        spender = getAddress(row.spender);
      const accounts = await wallet.request({ method: 'eth_requestAccounts' });
      if (!Array.isArray(accounts) || !accounts[0] || getAddress(accounts[0]) !== owner)
        throw new Error('Connect the owner of this approval.');
      await checkWalletChain(wallet, data.result, data.result);
      async function call(method: string, args: (string | bigint)[]) {
        const result = await wallet.request({
          method: 'eth_call',
          params: [{ to: row.token, data: iface.encodeFunctionData(method, args) }, 'latest'],
        });
        if (typeof result !== 'string') throw new Error('Current approval unavailable.');
        return iface.decodeFunctionResult(method, result)[0];
      }
      let payload: string;
      if (row.kind === 'token' && row.idHex) {
        if (
          getAddress(await call('ownerOf', [row.idHex])) !== owner ||
          getAddress(await call('getApproved', [row.idHex])) !== spender
        )
          throw new Error('This token approval changed. Refresh the list.');
        payload = iface.encodeFunctionData('approve', [zero, row.idHex]);
      } else if (row.kind === 'operator') {
        if (!(await call('isApprovedForAll', [owner, spender])))
          throw new Error('This operator approval is already inactive.');
        payload = iface.encodeFunctionData('setApprovalForAll', [spender, false]);
      } else {
        if ((await call('allowance', [owner, spender])) === 0n)
          throw new Error('This allowance is already zero.');
        payload = iface.encodeFunctionData('approve', [spender, 0n]);
      }
      if (selected !== row) throw new Error('The selected approval changed.');
      await checkWalletChain(wallet, data.result, data.result);
      const active = await wallet.request({ method: 'eth_accounts' });
      if (!Array.isArray(active) || !active[0] || getAddress(active[0]) !== owner)
        throw new Error('Your wallet account changed.');
      const hash = await wallet.request({
        method: 'eth_sendTransaction',
        params: [
          {
            chainId: toQuantity(data.result.chainId),
            from: owner,
            to: row.token,
            data: payload,
            value: '0x0',
          },
        ],
      });
      if (typeof hash !== 'string' || !/^0x[\da-f]{64}$/i.test(hash))
        throw new Error('Wallet did not return a transaction hash.');
      txHash = hash;
      selected = null;
    } catch (e) {
      notice = errorMessage(e);
    } finally {
      busy = false;
    }
  }
  function quantity(r: Approval) {
    if (r.value === null) return 'Unavailable';
    if (r.value === '0') return 'Inactive';
    if (r.kind === 'operator') return 'All tokens';
    if (r.idHex) return 'Token #' + BigInt(r.idHex);
    if (BigInt(r.value) === (1n << 256n) - 1n) return 'Unlimited';
    return r.decimals === null ? r.value + ' base units' : assetUnits(r.value, r.decimals);
  }
  function tab(value: string) {
    const q = new URLSearchParams({ owner: data.owner });
    if (value) q.set('standard', value);
    return '/tokenapprovalchecker?' + q;
  }
</script>

<ToolFrame
  title="Token Approval Checker"
  sidebar={false}
  description="Review token spending permissions for an address and revoke active approvals with its wallet."
>
  <div class="more-card service-panel">
    <form class="service-search" method="GET">
      <input
        class="more-input"
        name="owner"
        aria-label="Owner address"
        placeholder="Search by address (0x…)"
        required
        pattern={'0x[0-9a-fA-F]{40}'}
        value={data.owner}
      /><button class="more-button">Search</button><button
        class="more-button secondary"
        type="button"
        disabled={busy}
        onclick={connect}
      >
        {account ? short(account) : 'Connect to Web3'}
      </button>
    </form>
  </div>
  {#if data.error}<p class="more-error" role="alert">{data.error}</p>{/if}
  {#if data.result}
    <nav class="service-actions" aria-label="Token standard">
      {#each ['', 'ERC-20', 'ERC-721', 'ERC-1155', 'NFT'] as v}
        <a class="more-button" class:secondary={data.standard !== v} href={tab(v)}>
          {v === '' ? 'All tokens' : v === 'NFT' ? 'Other NFT operators' : v}
        </a>
      {/each}
    </nav>
    <p class="more-muted">
      Current permissions at indexed block <a href={'/block/' + data.result.blockNumber}>
        {data.result.blockNumber.toLocaleString('en-US')}
      </a>. {#if data.result.pending}{data.result.pending.toLocaleString('en-US')} transaction-bearing
        blocks await receipt indexing.{/if}
    </p>
    <Results
      columns={['Last Updated', 'Asset', 'Approved Spender', 'Allowance', 'Transaction', 'Action']}
      result={data.result}
      path={data.path}
      empty="No approval events indexed for this owner and token standard."
    >
      {#each data.result.items as r}
        <tr>
          <td title={datetime(r.timestamp)}>{age(r.timestamp, data.now)}</td><td>
            <a href={'/token/' + r.token} title={r.token}>{r.symbol ?? short(r.token)}</a>
            <span class="service-chip">{r.standard}</span>
          </td>
          <td><a href={'/address/' + r.spender} title={r.spender}>{short(r.spender)}</a></td>
          <td>{quantity(r)}</td><td>
            <a href={'/tx/' + r.txHash} title={r.txHash}>{short(r.txHash)}</a>
          </td><td>
            <button
              class="more-button secondary"
              disabled={busy || r.value === null || r.value === '0'}
              onclick={() => {
                selected = r;
                notice = '';
                txHash = '';
              }}
            >
              Revoke
            </button>
          </td>
        </tr>
      {/each}
    </Results>
    {#if selected}<div class="more-card service-panel">
        <h2>Revoke approval</h2>
        <p>
          Revoke {quantity(selected)} for
          <a href={'/address/' + selected.spender}>{selected.spender}</a>
          on <a href={'/token/' + selected.token}>{selected.symbol ?? selected.token}</a>.
        </p>
        <div class="service-actions">
          <button class="more-button" disabled={busy} onclick={() => selected && revoke(selected)}>
            Confirm in wallet
          </button>
          <button class="more-button secondary" disabled={busy} onclick={() => (selected = null)}>
            Cancel
          </button>
        </div>
      </div>{/if}
  {/if}
  {#if notice}<p class="more-error" role="alert">{notice}</p>{/if}
  {#if txHash}<p role="status">
      Revocation submitted. <a href={'/tx/' + txHash}>View transaction</a>
    </p>{/if}
</ToolFrame>
