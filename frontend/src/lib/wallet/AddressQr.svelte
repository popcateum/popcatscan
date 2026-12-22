<script lang="ts">
  import createQr from 'qrcode-generator';
  import { QrCode, X } from '@lucide/svelte';
  import CopyButton from '#lib/detail/CopyButton.svelte';

  let { address }: { address: string } = $props();
  let dialog: HTMLDialogElement;
  let qr = $state('');
  let failed = $state(false);

  function show() {
    dialog.showModal();
    if (qr) return;
    try {
      const code = createQr(0, 'M');
      code.addData(address);
      code.make();
      qr = code.createDataURL(6, 24);
      failed = false;
    } catch {
      failed = true;
    }
  }
</script>

<button
  class="qr-button"
  type="button"
  onclick={show}
  aria-label="Show address QR code"
  title="Show address QR code"
>
  <QrCode size={16} />
</button>
<dialog bind:this={dialog} aria-labelledby="wallet-qr-title">
  <header>
    <h2 id="wallet-qr-title">Address QR Code</h2>
    <form method="dialog">
      <button class="qr-button" aria-label="Close"><X size={19} /></button>
    </form>
  </header>
  <div class="content">
    {#if qr}
      <img src={qr} alt={'QR code for ' + address} width="216" height="216" />
    {:else}
      <p role="status">{failed ? 'QR code unavailable.' : 'Generating QR code…'}</p>
    {/if}
    <div class="address"><span>{address}</span> <CopyButton value={address} label="address" /></div>
  </div>
</dialog>

<style>
  .qr-button {
    border: 0;
    background: transparent;
    color: var(--muted);
    width: 28px;
    height: 28px;
    display: inline-grid;
    place-items: center;
    border-radius: var(--control-radius, 5px);
    padding: 0;
  }
  .qr-button:hover {
    color: var(--blue);
    background: var(--tint);
  }
  dialog {
    width: min(370px, calc(100% - 32px));
    padding: 0;
    background: var(--panel);
    color: var(--ink);
    border: 1px solid var(--line);
    border-radius: var(--control-radius, 12px);
    box-shadow: var(--popup-shadow, 0 15px 60px #10172230);
  }
  dialog::backdrop {
    background: #10172270;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    border-bottom: 1px solid var(--line);
    padding: 14px 18px;
  }
  h2 {
    font-size: 1rem;
    font-weight: 620;
  }
  .content {
    padding: 18px;
    display: grid;
    justify-items: center;
    gap: 14px;
  }
  img {
    background: white;
    image-rendering: pixelated;
    max-width: 100%;
    height: auto;
  }
  .address {
    font-size: 0.82rem;
    overflow-wrap: anywhere;
    text-align: center;
  }
</style>
