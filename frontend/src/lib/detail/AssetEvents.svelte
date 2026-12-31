<script lang="ts">
  import type { Transfer } from '#lib/assets/types.ts';
  import PnsName from '../PnsName.svelte';
  import type { PageResult } from '#lib/types.ts';
  import { assetAmount, nameOf, tokenUrl, walletLabel, zeroAddress } from '#lib/assets/format.ts';
  import { count } from '#lib/format.ts';
  let {
    events,
    filter,
    subject,
  }: { events: PageResult<Transfer>; filter: 'address' | 'tx'; subject: string } = $props();
</script>

{#if events.total}
  <section class="explorer-card explorer-section">
    <h2 class="explorer-card-heading">
      Asset Transfers <span class="explorer-muted">({count(events.total)})</span>
    </h2>
    <div class="explorer-table-scroll">
      <table>
        <thead>
          <tr><th>Asset</th><th>Standard</th><th>From</th><th>To</th><th>Amount / Token ID</th></tr>
        </thead><tbody>
          {#each events.items as e (e.hash + ':' + e.logIndex + ':' + e.batchIndex)}<tr>
              <td><a href={tokenUrl(e.contractAddress, e.tokenId)}>{nameOf(e)}</a></td><td>
                {e.standard}
              </td>
              {#each [e.from, e.to] as address}<td>
                  {#if address === zeroAddress}<span class="explorer-muted">
                      {walletLabel(address)}
                    </span>{:else}<a href={'/address/' + address} title={address}>
                      <PnsName {address} />{walletLabel(address)}
                    </a>{/if}
                </td>{/each}
              <td>
                {#if e.tokenId === null}{assetAmount(e.amount, e.decimals, e.symbol)}{:else}<a
                    href={tokenUrl(e.contractAddress, e.tokenId)}
                  >
                    #{e.tokenId}
                  </a>
                  × {BigInt(e.amount).toLocaleString('en-US')}{/if}
              </td>
            </tr>{/each}
        </tbody>
      </table>
    </div>
    <div class="more">
      <a href={'/tokentxns?' + filter + '=' + subject}>All ERC-20 transfers</a><a
        href={'/nft-transfers?' + filter + '=' + subject}
      >
        All NFT transfers
      </a>
    </div>
  </section>
{/if}

<style>
  .more {
    display: flex;
    gap: 18px;
    border-top: 1px solid var(--line);
    padding: 12px 20px;
    font-size: 0.8rem;
  }
</style>
