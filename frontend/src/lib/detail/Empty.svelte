<script lang="ts">
  let { title, body = '' }: { title: string; body?: string } = $props();
</script>

<div class="explorer-empty">
  <svg
    width="32"
    height="32"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.4"
    aria-hidden="true"
  >
    <circle cx="10.5" cy="10.5" r="6.8" /><path d="m16 16 4.5 4.5" />
  </svg>
  <strong>{title}</strong>{#if body}<p>{body}</p>{/if}
</div>
