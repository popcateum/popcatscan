<script lang="ts">
  let { name, src = '/brand.svg' }: { name: string; src?: string } = $props();
</script>

<a class="brand" href="/" aria-label={name + ' home'}>
  <img alt="" {src} width="35" height="35" /><span dir="auto" title={name}>{name}</span>
</a>

<style>
  .brand {
    display: inline-flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
    color: var(--ink);
    font-size: 1.57rem;
    font-weight: 400;
    letter-spacing: -1.25px;
    line-height: 1.2;
    text-decoration: none;
  }
  .brand span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .brand img {
    flex: none;
    border-radius: 10px;
  }
</style>
