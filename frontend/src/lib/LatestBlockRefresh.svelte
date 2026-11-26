<script lang="ts">
  import { invalidate } from '$app/navigation';
  import { onMount } from 'svelte';

  let { hash, live }: { hash: string | null; live: boolean } = $props();

  onMount(() => {
    const controller = new AbortController();
    let pending = false;
    let lastRefresh = performance.now();

    async function check() {
      if (document.hidden || pending) return;
      pending = true;
      try {
        // Keep ages and other overview data fresh even while the chain is quiet.
        if (performance.now() - lastRefresh < 15_000) {
          if (!live) return;
          const response = await fetch('/blocks/latest', { signal: controller.signal });
          if (!response.ok || (await response.json()).hash === hash) return;
        }
        if (controller.signal.aborted || document.hidden) return;
        await invalidate('explorer:overview');
        lastRefresh = performance.now();
      } catch {
        // The next visible poll retries after a network interruption.
      } finally {
        pending = false;
      }
    }

    const timer = window.setInterval(check, 1000);
    document.addEventListener('visibilitychange', check, { signal: controller.signal });
    return () => {
      clearInterval(timer);
      controller.abort();
    };
  });
</script>
