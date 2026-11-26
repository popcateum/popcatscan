<script lang="ts">
  import { walletLabel } from './format';
  let { address }: { address: string } = $props();
</script>

<a class="explorer-code" href={'/address/' + address} title={address}>{walletLabel(address)}</a>
