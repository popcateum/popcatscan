<script lang="ts">
  let { size = 23 }: { size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true" fill="none">
  <path d="M12 1 5.2 12.1 12 16.1z" fill="currentColor" opacity=".68" />
  <path d="m12 1 6.8 11.1-6.8 4z" fill="currentColor" />
  <path d="m5.2 13.6 6.8 9.6v-5.7z" fill="currentColor" opacity=".65" />
  <path d="M18.8 13.6 12 23.2v-5.7z" fill="currentColor" />
  <path d="m5.2 12.1 6.8-3 6.8 3-6.8 4z" fill="currentColor" opacity=".46" />
</svg>
