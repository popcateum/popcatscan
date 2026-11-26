<script lang="ts">
  import ToolFrame from '#lib/more/ToolFrame.svelte';
  import { datetime } from '#lib/detail/format.ts';
  import type { PageData } from './$types';
  import '#lib/more/services/services.css';
  let { data }: { data: PageData } = $props();
</script>

<ToolFrame title="Verified Message Signature" sidebar={false}>
  <section class="more-card service-panel">
    <h2>Signature #{data.record.id}</h2>
    <dl>
      <dt>Address</dt>
      <dd><a href={'/address/' + data.record.signer}>{data.record.signer}</a></dd>
      <dt>Published</dt>
      <dd>{datetime(data.record.timestamp)}</dd>
      <dt>Message</dt>
      <dd class="service-message">{data.record.message}</dd>
      <dt>Signature</dt>
      <dd class="service-code">{data.record.signature}</dd>
    </dl>
    <a href="/verifiedSignatures">View published signatures</a>
  </section>
</ToolFrame>

<style>
  dt {
    color: var(--muted);
    font-size: 0.84rem;
  }
  dd {
    margin: 0.25rem 0 1rem;
    overflow-wrap: anywhere;
  }
</style>
