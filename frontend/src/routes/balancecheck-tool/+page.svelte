<script lang="ts">
  import { untrack } from 'svelte';
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import { convertUnit } from '#lib/more/devtools/units.ts';
  import { currencySymbol } from '#lib/network.ts';
  const symbol = $derived(currencySymbol());
  import type { PageData } from './$types';
  import '#lib/more/devtools/devtools.css';
  let { data }: { data: PageData } = $props();
  let mode = $state(untrack(() => data.fields.mode)),
    asset = $state(untrack(() => (data.fields.token ? 'token' : 'native')));
  $effect(() => {
    mode = data.fields.mode;
    asset = data.fields.token ? 'token' : 'native';
  });
</script>

<ToolFrame
  title="Account Balance Checker"
  description="Look up a native or token balance at the latest block, a historical block, or the end of a UTC date."
>
  <section class="more-card dev-panel">
    <form method="get" action="/balancecheck-tool">
      <div class="dev-radios">
        <label>
          <input type="radio" bind:group={asset} value="native" />{symbol} Balance
        </label><label><input type="radio" bind:group={asset} value="token" />Token Balance</label>
      </div>
      <label>
        Account Address<input name="a" required placeholder="0x…" value={data.fields.address} />
      </label>
      {#if asset === 'token'}<label>
          Token Contract Address<input
            name="token"
            required
            placeholder="0x…"
            value={data.fields.token}
          />
        </label>{/if}
      <label>
        Check Balance At<select name="at" bind:value={mode}>
          <option value="latest">Latest Block</option><option value="block">
            Block Number
          </option><option value="date">Date (UTC)</option>
        </select>
      </label>
      {#if mode === 'block'}<label>
          Block Number<input
            name="block"
            required
            type="number"
            min="0"
            step="1"
            value={data.fields.block}
          />
        </label>{:else if mode === 'date'}<label>
          Date (UTC)<input name="date" required type="date" value={data.fields.date} />
        </label>{/if}
      <div class="dev-actions"><button class="more-button">Check Balance</button></div>
    </form>
    {#if data.error}<p class="more-error" role="alert">{data.error}</p>{/if}
  </section>
  {#if data.result}{@const r = data.result}
    <section class="more-card dev-panel">
      <h2>Account Balance</h2>
      <p class="amount">
        {r.decimals == null ? r.raw : convertUnit(r.raw, 0, r.decimals)}
        {r.token ? (r.decimals == null ? 'base units' : 'tokens') : symbol}
      </p>
      <p>
        <a href={'/address/' + r.address}>{r.address}</a> at
        <a href={'/block/' + r.block}>Block {r.block.toLocaleString('en-US')}</a>
      </p>
      <p class="more-muted">{new Date(r.timestamp * 1000).toUTCString()}</p>
      {#if r.token}<a href={'/token/' + r.token}>View token</a>{/if}
    </section>{/if}
</ToolFrame>

<style>
  .amount {
    font-size: 1.35rem;
    font-weight: 600;
  }
</style>
