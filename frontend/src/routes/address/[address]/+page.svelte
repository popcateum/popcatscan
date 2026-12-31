<script lang="ts">
  import ReportTools from '#lib/reports/ReportTools.svelte';
  import {
    ArrowUpRight,
    BadgeCheck,
    Box,
    Code2,
    Coins,
    Layers3,
    Network,
  } from '@lucide/svelte';
  import type { PageData } from './$types';
  import CopyButton from '#lib/detail/CopyButton.svelte';
  import HelpTooltip from '#lib/detail/HelpTooltip.svelte';
  import { age, datetime, num, short, units } from '#lib/detail/format.ts';
  import { usd } from '#lib/format.ts';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import AddressQr from '#lib/wallet/AddressQr.svelte';
  import HoldingsMenu from '#lib/wallet/HoldingsMenu.svelte';
  import NameTag from '#lib/wallet/NameTag.svelte';
  import WalletActivity from '#lib/wallet/WalletActivity.svelte';
  import PnsName from '#lib/PnsName.svelte';
  import WalletNav from '#lib/wallet/WalletNav.svelte';
  import '#lib/detail/detail.css';

  let { data }: { data: PageData } = $props();
  const address = $derived(data.account.address);
  const path = $derived('/address/' + address);
  const profile = $derived(data.profile);
  const creator = $derived(profile?.contractCreator);
  const tracker = $derived(profile?.tokenTracker);
  const tokenStandard = $derived(tracker?.standard ?? data.account.tokenStandard);
  const tokenName = $derived(tracker?.name?.trim());
  const tokenSymbol = $derived(tracker?.symbol?.trim());
  const tokenLabel = $derived(
    tokenName && tokenSymbol && tokenName !== tokenSymbol
      ? `${tokenName} (${tokenSymbol})`
      : tokenName || tokenSymbol,
  );
  const displayAddress = $derived(profile?.checksumAddress ?? address);
  const chain = $derived(profile?.chainName || data.chainName);
  const chainId = $derived(profile?.chainId ?? data.overview?.chainId);
  const chainKey = $derived(String(chainId ?? chain));
  const isContract = $derived(
    Boolean(
      creator || data.account.verifiedContract || tokenStandard || profile?.accountType === 'contract',
    ),
  );
  const kind = $derived(isContract ? 'Contract' : 'Address');
  const hue = $derived(parseInt(address.slice(2, 8), 16) % 360);
  const usdBalance = $derived(
    profile?.balanceWei != null && data.market
      ? (Number(profile.balanceWei) / 1e18) * data.market.usd
      : null,
  );
</script>

<svelte:head><title>{data.account.systemLabel ?? kind} {address} | PopcatScan</title></svelte:head>
<div class="explorer container wallet">
  <header class="identity">
    <div class="identity-main">
      <div class="address-heading">
        <svg
          viewBox="0 0 7 7"
          class="identicon"
          aria-hidden="true"
          style:color={'hsl(' + hue + ' 46% 43%)'}
          style:background={'hsl(' + hue + ' 44% 86%)'}
        >
          {#each Array(25) as _, i}
            {#if parseInt(address[2 + Math.floor(i / 5) * 3 + Math.min(i % 5, 4 - (i % 5))], 16) % 2}
              <rect
                x={1 + (i % 5)}
                y={1 + Math.floor(i / 5)}
                width="1"
                height="1"
                fill="currentColor"
              />
            {/if}
          {/each}
        </svg>
        <h1>{data.account.systemLabel ?? kind}</h1>
      </div>
      <PnsName {address} mode="profile" />
      <div class="address-line">
        <span class="address">{displayAddress}</span>
        <span class="tools">
          <CopyButton value={displayAddress} label="address" />
          {#key displayAddress}<AddressQr address={displayAddress} />{/key}
        </span>
      </div>
    </div>
    <a class="api" href="/api-docs#address-api"><Code2 size={14} /> API Docs</a>
  </header>

  {#if data.account.verifiedContract || profile?.accountType === 'delegated'}
    <div class="labels">
      {#if data.account.verifiedContract}<a href={'/contractsVerified/' + address}>
          <BadgeCheck size={14} /> Verified Contract
        </a>{/if}
      {#if profile?.accountType === 'delegated'}<span>Delegated Account</span>{/if}
    </div>
  {/if}

  {#if isContract}<ReportTools kind="contract" {address} notices={data.notices} live={data.overview?.dataMode === 'live'}/>{/if}
  <div class="summary">
    <section class="panel summary-card" aria-labelledby="wallet-overview">
      <h2 id="wallet-overview">Overview</h2>
      <dl>
        <div>
          <dt>{symbol} Balance</dt>
          <dd class="balance">
            <span class="coin" aria-hidden="true">{#if data.branding?.chainLogo}<img src={data.branding.chainLogo} width="16" height="16" alt="" />{:else}<Coins size={13} />{/if}</span>
            {#if profile?.balanceWei != null}
              <span title={profile.balanceWei + ' wei'}>
                {units(profile.balanceWei, 18)}
                {symbol}
              </span>
            {:else}<span class="muted">Unavailable</span>{/if}
          </dd>
        </div>
        <div>
          <dt>{symbol} Value</dt>
          <dd>
            {#if usdBalance != null && data.market}{usd(usdBalance)}
              <span class="muted">(@ {usd(data.market.usd)}/{symbol})</span>
            {:else}<span class="muted">
                {data.market ? 'Balance unavailable' : 'USD price unavailable'}
              </span>{/if}
          </dd>
        </div>
        <div>
          <dt>Token Holdings</dt>
          <dd>
            {#key address}
              <HoldingsMenu
                holdings={profile?.holdings ?? null}
                complete={profile?.holdingsComplete ?? false}
                href={path + '?tab=assets'}
              />
            {/key}
          </dd>
        </div>
      </dl>
    </section>

    <section class="panel summary-card" aria-labelledby="wallet-more">
      <h2 id="wallet-more">More Info</h2>
      <dl>
        <div>
          <dt>Private Name Tags</dt>
          <dd>
            {#key chainKey + address}<NameTag {address} network={chain} {chainKey} />{/key}
          </dd>
        </div>
        {#if isContract}
          <div>
            <dt>Contract Creator</dt>
            {#if creator}
              <dd class="summary-links">
                <a href={'/address/' + creator.deployer} title={creator.deployer}>
                  {short(creator.deployer)}
                </a>
                <span class="divider" aria-hidden="true">|</span>
                <a
                  class="creation-tx"
                  href={'/tx/' + creator.txHash}
                  title={datetime(creator.timestamp)}
                  aria-label={'Creation transaction, ' + age(creator.timestamp, data.now)}
                >
                  {age(creator.timestamp, data.now)} <ArrowUpRight size={12} />
                </a>
              </dd>
            {:else}
              <dd class="muted">No indexed deployment</dd>
            {/if}
          </div>
        {/if}
        {#if tokenStandard}
          <div>
            <dt>Token Tracker</dt>
            <dd class="summary-links">
              <a class="tracker-link" href={'/token/' + address}>
                {#if tokenStandard === 'ERC-20'}<Coins size={15} />{:else}<Layers3 size={15} />{/if}
                <span>{tokenLabel || tokenStandard}</span>
              </a>
              {#if tokenLabel}<span class="token-standard">{tokenStandard}</span>{/if}
            </dd>
          </div>
        {:else}
          {#if !isContract}
            <div>
              <dt>Transactions Sent</dt>
              <dd class="milestones">
                {#if profile?.firstSent && profile.latestSent}
                  <span>
                    <span class="muted">Latest</span>
                    <a
                      href={'/tx/' + profile.latestSent.hash}
                      title={datetime(profile.latestSent.timestamp)}
                    >
                      {age(profile.latestSent.timestamp, data.now)}
                      <ArrowUpRight size={11} />
                    </a>
                  </span>
                  <span>
                    <span class="muted">{profile.fromGenesis ? 'First' : 'First indexed'}</span>
                    <a
                      href={'/tx/' + profile.firstSent.hash}
                      title={datetime(profile.firstSent.timestamp)}
                    >
                      {age(profile.firstSent.timestamp, data.now)}
                      <ArrowUpRight size={11} />
                    </a>
                  </span>
                {:else}
                  <span class="muted">{profile ? 'No indexed sent transactions' : 'Unavailable'}</span>
                {/if}
              </dd>
            </div>
          {/if}
          <div>
            <dt>
              Funded By <HelpTooltip
                name="Funded By"
                size={12}
                help={'First successful direct transfer of ' +
                  symbol +
                  ' to this address. Block rewards and internal transfers are excluded.'}
              />
            </dt>
            <dd>
              {#if profile?.fundedBy}
                <a href={'/address/' + profile.fundedBy.from} title={profile.fundedBy.from}>
                  {short(profile.fundedBy.from)}
                </a>
                <span class="divider">|</span>
                <a href={'/tx/' + profile.fundedBy.hash} title={datetime(profile.fundedBy.timestamp)}>
                  {age(profile.fundedBy.timestamp, data.now)}
                </a>
              {:else}<span class="muted">
                  {profile ? 'No indexed incoming transfer' : 'Unavailable'}
                </span>{/if}
            </dd>
          </div>
        {/if}
      </dl>
    </section>

    <section class="panel summary-card network-card" aria-labelledby="wallet-network">
      <h2 id="wallet-network">Network Info</h2>
      <dl>
        <div>
          <dt>Network</dt>
          <dd class="network-name">
            {#if data.branding?.chainLogo}<img src={data.branding.chainLogo} width="16" height="16" alt="" />{:else}<Network size={14} />{/if}{chain}
            {#if chainId != null}<span class="chain-id">Chain ID {chainId}</span>{/if}
          </dd>
        </div>
        <div>
          <dt>Account Nonce</dt>
          <dd>
            {#if profile?.nonce != null}{BigInt(profile.nonce).toLocaleString('en-US')}{:else}<span
                class="muted"
              >
                Unavailable
              </span>{/if}
          </dd>
        </div>
        <div>
          <dt>Indexed Through Block</dt>
          <dd>
            {#if profile?.blockNumber != null}<a
                class="height"
                href={'/block/' + profile.blockNumber}
              >
                <Box size={14} />
                {num(profile.blockNumber)}
              </a>{:else}<span class="muted">Unavailable</span>{/if}
          </dd>
        </div>
      </dl>
    </section>
  </div>

  <div class="explorer-toolbar">
    {#if data.protocol}
      <span>Since Amsterdam, this system address emits EIP-7708 logs for native {symbol} transfers.
        From and To identify the actual sender and recipient.</span>
      <a href="/native-transfers">All native {symbol} transfers</a>
    {:else}
      <a href={'/native-transfers?address=' + address}>Native {symbol} transfers</a>
      {#if data.account.systemLabel?.startsWith('Builder')}
        <a href="https://popcornscan.popcateum.org/builders?tab=requests">Builder requests on PopcornScan</a>
      {/if}
    {/if}
  </div>
  <WalletNav {address} protocol={data.protocol} tab={data.tab} verified={data.account.verifiedContract} {isContract} />
  <WalletActivity {data} />
</div>

<style>
  .wallet {
    padding-top: 21px;
  }
  .identity,
  .identity-main,
  .address-heading,
  .address-line,
  .tools,
  .api,
  .labels,
  .labels > * {
    display: flex;
    align-items: center;
  }
  .identity {
    gap: 12px;
    justify-content: space-between;
    padding: 0 0 17px;
    margin-bottom: 17px;
    border-bottom: 1px solid var(--line);
  }
  .identity-main {
    gap: 12px;
    min-width: 0;
    flex-wrap: wrap;
  }
  .address-heading {
    gap: 8px;
  }
  .identicon {
    width: 27px;
    height: 27px;
    border-radius: 50%;
    flex: none;
  }
  h1 {
    font-size: 1.27rem;
    letter-spacing: -0.035em;
    line-height: 1.4;
    font-weight: 630;
  }
  .address-line {
    gap: 8px;
    min-width: 0;
  }
  .address {
    font-size: 0.97rem;
    overflow-wrap: anywhere;
  }
  .tools {
    gap: 1px;
    flex: none;
  }
  a.api {
    flex: none;
    gap: 5px;
    padding: 4px 9px;
    border: 1px solid var(--line);
    background: var(--panel);
    border-radius: var(--control-radius, 6px);
    color: var(--ink);
    font-size: 0.8rem;
  }
  a.api:hover {
    text-decoration: none;
    background: var(--tint);
  }
  .labels {
    gap: 7px;
    margin: -3px 0 13px;
    flex-wrap: wrap;
  }
  .labels > * {
    padding: 2px 8px;
    background: var(--accent-tint);
    border-radius: var(--control-radius, 20px);
    gap: 5px;
    font-size: 0.75rem;
  }
  .summary {
    display: grid;
    gap: 13px;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    align-items: stretch;
  }
  .summary-card {
    padding: 15px 18px 16px;
    min-width: 0;
  }
  h2 {
    font-size: 0.99rem;
    font-weight: 630;
    line-height: 1.45;
    letter-spacing: -0.017em;
  }
  dl {
    margin: 13px 0 0;
    display: grid;
    row-gap: 14px;
  }
  dl > div {
    min-width: 0;
  }
  dt {
    font-size: 0.68rem;
    font-weight: 530;
    text-transform: uppercase;
    color: var(--muted);
    letter-spacing: 0.046em;
    margin: 0 0 3px;
  }
  dt :global(svg) {
    vertical-align: -2px;
  }
  dd {
    font-size: 0.855rem;
    margin: 0;
    line-height: 1.5;
    overflow-wrap: anywhere;
  }
  .balance {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .coin {
    display: grid;
    place-items: center;
    background: var(--accent-tint);
    color: var(--blue);
    border: 1px solid color-mix(in srgb, var(--blue) 18%, var(--line));
    border-radius: 50%;
    width: 19px;
    height: 19px;
    flex-shrink: 0;
  }
  .milestones {
    display: flex;
    gap: 3px 12px;
    flex-wrap: wrap;
  }
  .milestones > span {
    white-space: nowrap;
  }
  .milestones a {
    color: var(--ink);
  }
  .milestones a:hover {
    color: var(--blue);
  }
  .milestones :global(svg) {
    color: var(--muted);
    vertical-align: -1px;
  }
  .divider {
    padding: 0 3px;
    color: var(--line);
  }
  .summary-links {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 3px 6px;
  }
  .summary-links .divider {
    padding: 0;
  }
  .creation-tx,
  .tracker-link {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .tracker-link {
    min-width: 0;
  }
  .tracker-link :global(svg) {
    flex: none;
  }
  .token-standard {
    padding: 1px 6px;
    border-radius: var(--control-radius, 4px);
    color: var(--muted);
    background: var(--tint);
    font-size: 0.69rem;
    white-space: nowrap;
  }
  .network-name,
  .height {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    flex-wrap: wrap;
  }
  .network-name :global(svg) {
    color: var(--blue);
  }
  .chain-id {
    color: var(--muted);
    background: var(--tint);
    padding: 1px 5px;
    border-radius: var(--control-radius, 4px);
    font-size: 0.69rem;
  }
  @media (min-width: 900px) {
    .network-card dl {
      row-gap: 17px;
    }
  }
  @media (max-width: 900px) {
    .summary {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .network-card {
      grid-column: 1 / -1;
    }
    .network-card dl {
      grid-template-columns: 1.1fr 0.75fr 1fr;
      column-gap: 12px;
    }
  }
  @media (max-width: 650px) {
    .wallet {
      padding-top: 14px;
    }
    .identity {
      position: relative;
      padding-bottom: 13px;
      margin-bottom: 12px;
    }
    .identity-main {
      width: 100%;
      gap: 5px;
    }
    .address-heading {
      width: 100%;
      padding-right: 82px;
    }
    .address-line {
      width: 100%;
      justify-content: space-between;
      gap: 4px;
    }
    .address {
      font-size: 0.85rem;
    }
    a.api {
      position: absolute;
      top: 0;
      right: 0;
    }
    .summary {
      grid-template-columns: minmax(0, 1fr);
      gap: 9px;
    }
    .summary-card {
      padding: 13px 14px;
    }
    dl {
      margin-top: 10px;
      row-gap: 10px;
    }
    .network-card {
      grid-column: auto;
    }
    .network-card dl {
      grid-template-columns: 1fr 1fr;
      row-gap: 8px;
    }
    .network-card dl > div:first-child {
      grid-column: 1 / -1;
    }
  }
  :global(:where([data-design='popcateum'])) {
    a.api {
      border: 2px solid;
      border-color: var(--edge);
      box-shadow: var(--key-shadow);
      background: var(--mint);
      color: var(--navy);
    }
    a.api:hover {
      background: var(--mint);
      filter: brightness(1.07);
    }
    h2 {
      font: 0.86rem/1.5 var(--pixel);
      letter-spacing: normal;
      border-bottom: 1px dashed var(--line);
      padding-bottom: 0.6rem;
    }
  }
</style>
