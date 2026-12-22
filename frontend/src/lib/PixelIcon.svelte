<script lang="ts">
  import arrow from 'pixelarticons/svg/arrow-right.svg';
  import block from 'pixelarticons/svg/archive.svg';
  import blocks from 'pixelarticons/svg/card-stack.svg';
  import chart from 'pixelarticons/svg/chart-bar.svg';
  import check from 'pixelarticons/svg/check.svg';
  import close from 'pixelarticons/svg/close.svg';
  import code from 'pixelarticons/svg/code.svg';
  import coin from 'pixelarticons/svg/coin.svg';
  import down from 'pixelarticons/svg/chevron-down.svg';
  import file from 'pixelarticons/svg/file-alt.svg';
  import grid from 'pixelarticons/svg/grid.svg';
  import menu from 'pixelarticons/svg/menu.svg';
  import network from 'pixelarticons/svg/radio-tower.svg';
  import search from 'pixelarticons/svg/search.svg';
  import server from 'pixelarticons/svg/server.svg';
  import up from 'pixelarticons/svg/arrow-bar-up.svg';

  const icons = {
    arrow, block, blocks, chart, check, close, code, coin,
    down, file, grid, menu, network, search, server, up,
  };
  let { name, size = 20 }: { name: keyof typeof icons; size?: number } = $props();
</script>

<span
  aria-hidden="true"
  style:--icon={'url("' + icons[name] + '")'}
  style:width={size + 'px'}
></span>

<style>
  span {
    display: inline-block;
    aspect-ratio: 1;
    flex: none;
    background: currentColor;
    mask: var(--icon) center / contain no-repeat;
  }
</style>
