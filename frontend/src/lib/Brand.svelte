<script lang="ts">
  import { defaultSiteLogo, popcateum } from './design.ts';
  let { name, src = defaultSiteLogo }: { name: string; src?: string } = $props();
</script>

<a class="brand" href="/" aria-label={name + ' home'}>
  <img alt="" {src} width={popcateum ? 28 : 35} height={popcateum ? 37 : 35} />
  <span dir="auto" title={name}>{name}</span>
</a>

<style>
  .brand {
    display: inline-flex;
    align-items: center;
    min-width: 0;
    color: var(--ink);
    text-decoration: none;
  }
  .brand span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .brand img {
    flex: none;
  }

  :global(:where([data-design='classic'])) {
    .brand {
      gap: 9px;
      font-size: 1.57rem;
      font-weight: 400;
      letter-spacing: -1.25px;
      line-height: 1.2;
    }
    .brand img {
      border-radius: 10px;
    }
  }

  :global(:where([data-design='popcateum'])) {
    .brand {
      gap: 0.65rem;
      font: 1.18rem/1.3 var(--brand);
      text-transform: uppercase;
      letter-spacing: -0.055em;
    }
    .brand img {
      object-fit: contain;
    }
    @media (max-width: 70rem) {
      .brand {
        font-size: 1rem;
        gap: 0.45rem;
      }
    }
    @media (max-width: 25rem) {
      .brand {
        font-size: 0.88rem;
      }
      .brand img {
        width: 23px;
        height: 31px;
      }
    }
  }
</style>
