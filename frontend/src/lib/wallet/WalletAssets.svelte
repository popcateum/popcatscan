<script lang="ts">
  import { page } from '$app/state';
  import { Coins } from '@lucide/svelte';
  import type { WalletProfile } from './types';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import { assetAmount, assetUnits, tokenUrl } from '#lib/assets/format.ts';
  import TokenCell from '#lib/assets/TokenCell.svelte';
  import '#lib/assets/assets.css';

  let { profile }: { profile: WalletProfile | null } = $props();
</script>

<section class="explorer-card" aria-label="Assets">
  <h2 class="explorer-card-heading">Asset holdings</h2>
  {#if profile}
    <div class="explorer-table-scroll">
      <table>
        <thead>
          <tr>
            <th scope="col">Asset</th><th scope="col">Type</th><th scope="col">Token ID</th><th
              scope="col"
              class="explorer-right"
            >
              Balance
            </th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td>
              <div class="asset-cell">
                <span class="asset-icon">{#if page.data.branding?.chainLogo}<img src={page.data.branding.chainLogo} width="18" height="18" alt="" />{:else}<Coins size={16} />{/if}</span>
                <div>
                  <strong>{symbol}</strong><span class="asset-sub">{profile.chainName}</span>
                </div>
              </div>
            </td>
            <td>Native</td><td>—</td><td class="explorer-right">
              {profile.balanceWei === null
                ? 'Unavailable'
                : assetAmount(profile.balanceWei, 18, symbol)}
            </td>
          </tr>
          {#each profile.holdings as holding (holding.contractAddress + ':' + holding.tokenId)}
            <tr>
              <td><TokenCell item={holding} address={holding.contractAddress} /></td>
              <td>{holding.standard}</td>
              <td>
                {#if holding.tokenId === null}—{:else}<a
                    class="asset-clamp"
                    title={holding.tokenId}
                    href={tokenUrl(holding.contractAddress, holding.tokenId)}
                  >
                    {holding.tokenId}
                  </a>{/if}
              </td>
              <td class="explorer-right">
                {holding.standard === 'ERC-20'
                  ? assetAmount(holding.amount, holding.decimals, holding.symbol)
                  : assetUnits(holding.amount, 0)}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p>
      {profile.holdingsComplete
        ? 'Token balances are calculated from indexed transfer events.'
        : 'Token balances reflect the available transfer history. Coverage is partial.'}
    </p>
  {:else}<p>Wallet balances are temporarily unavailable.</p>{/if}
</section>

<style>
  p {
    border-top: 1px solid var(--line);
    padding: 0.9rem 1.25rem;
    color: var(--muted);
    font-size: 0.8rem;
  }
</style>
