<script lang="ts">
  import { ImagePlus } from '@lucide/svelte';

  let {
    label,
    accept,
    disabled = false,
    describedBy,
    filename = '',
    onselect,
  }: {
    label: string;
    accept: string;
    disabled?: boolean;
    describedBy?: string;
    filename?: string;
    onselect: (file: File) => void;
  } = $props();

  function choose(event: Event & { currentTarget: HTMLInputElement }) {
    const input = event.currentTarget;
    const file = input.files?.[0];
    if (file) {
      // The form keeps the prepared image, so selecting the same source again is fine.
      input.value = '';
      onselect(file);
    }
  }
</script>

<span class="image-picker">
  <span class="trigger">
    <input
      type="file"
      {accept}
      {disabled}
      aria-label={label}
      aria-describedby={describedBy}
      onchange={choose}
    />
    <span class="face" aria-hidden="true"><ImagePlus size={16} strokeWidth={1.75} />{label}</span>
  </span>
  {#if filename}<span class="filename" title={filename}>{filename}</span>{/if}
</span>

<style>
  .image-picker {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.4rem 0.65rem;
    min-width: 0;
  }
  .trigger {
    position: relative;
    display: inline-flex;
    max-width: 100%;
  }
  .image-picker .trigger > input {
    position: absolute;
    inset: 0;
    z-index: 1;
    margin: 0;
    padding: 0;
    width: 100%;
    height: 100%;
    opacity: 0;
    cursor: pointer;
  }
  input::file-selector-button {
    cursor: inherit;
  }
  .face {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.45rem;
    min-height: 36px;
    padding: 0.43rem 0.8rem;
    border: 1px solid color-mix(in srgb, var(--blue) 30%, var(--line));
    border-radius: 0.5rem;
    background: var(--accent-tint);
    color: color-mix(in srgb, var(--blue) 72%, var(--ink));
    font-size: 0.85rem;
    font-weight: 550;
    line-height: 1.35;
  }
  .face :global(svg) {
    flex: none;
  }
  input:enabled:hover + .face,
  input:enabled:active + .face {
    border-color: var(--blue);
    background: color-mix(in srgb, var(--blue) 12%, var(--accent-tint));
  }
  input:focus-visible + .face {
    outline: 2px solid var(--blue);
    outline-offset: 3px;
  }
  .image-picker .trigger > input:disabled {
    cursor: default;
  }
  input:disabled + .face {
    opacity: 0.55;
  }
  .filename {
    min-width: 0;
    overflow-wrap: anywhere;
    color: var(--muted);
    font-weight: 400;
    font-size: 0.8rem;
  }
  @media (forced-colors: active) {
    .face {
      border-color: ButtonText;
    }
    input:focus-visible + .face {
      outline-color: Highlight;
    }
  }
</style>
