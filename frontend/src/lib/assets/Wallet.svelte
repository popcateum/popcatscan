<script lang="ts">
  import { walletLabel } from './format';
  import PnsName from '../PnsName.svelte';
  let { address }: { address: string } = $props();
</script>

<a class="explorer-code" href={'/address/' + address} title={address}><PnsName {address} />{walletLabel(address)}</a>
