<div class="illustration" role="img" aria-label="Retro desktop computer displaying the Popcateum logo against a pixel sunset">
  <i class="spark outside s1"></i><i class="spark outside s2"></i><i class="spark outside s3"></i>
  <div class="machine">
    <div class="monitor">
      <div class="bezel">
        <div class="glass">
          <i class="sky-stars"></i>
          <div class="sun"></div>
          <div class="horizon"><div class="grid"></div></div>
          <picture>
            <source media="(prefers-reduced-motion: reduce)" srcset="/images/Popcat.png">
            <img class="screen-logo" src="/images/popcateum-pop.gif" width="378" height="430" alt="">
          </picture>
        </div>
      </div>
      <div class="chin"><span class="mark">POP</span><span class="vents"></span><i class="led"></i></div>
    </div>
    <div class="stand"></div>
    <div class="base"><i class="base-vents"></i><i class="drive"></i><i class="switch"></i></div>
    <div class="foot left"></div><div class="foot right"></div>
  </div>
</div>

<style>
  .illustration {
    --ink: #161331;
    width: min(100%, 27rem);
    aspect-ratio: 1.23;
    position: relative;
    container-type: inline-size;
    margin-inline: auto;
  }
  .machine { font-size: 1cqw; position: absolute; inset: 2% 6% 6% 5%; filter: drop-shadow(1.3em 1.5em 0 #07066d); }
  .monitor {
    position: absolute; z-index: 2; inset: 0 4% 20%;
    background: #d5cfc8;
    border: 1em solid var(--ink);
    box-shadow: inset 1.3em 1.3em #fff5e6, inset -1.7em -1.4em #817d8c, inset -2.6em -2.1em #b3aab1;
    clip-path: polygon(0 2.5%, 2% 2.5%, 2% 0, 98% 0, 98% 2.5%, 100% 2.5%, 100% 98%, 98% 98%, 98% 100%, 2% 100%, 2% 98%, 0 98%);
  }
  .bezel { position: absolute; inset: 8% 7% 18%; padding: 1.5em; background: #535063; border: 1.1em solid; border-color: #a49ba5 #f1e9de #f1e9de #a49ba5; }
  .glass { position: relative; width: 100%; height: 100%; isolation: isolate; overflow: hidden; background: linear-gradient(#1c174e 1%, #483077 45%, #a5629a 80%, #e1a0bb); border: 0.65em solid #28233a; border-radius: 4% / 6%; }
  .glass::after { content: ''; position: absolute; inset: 0; pointer-events: none; background: repeating-linear-gradient(transparent 0 2px, #19113329 2px 3px); }
  .sky-stars { position: absolute; width: .58em; height: .58em; background: #faeee9; left: 8%; top: 20%; box-shadow: 8em 2em #f8c4e0, 20em -4em #fff, 29em 4em #edc4d8, 41em -2em #fff, 53em 0 #fff, 58em 12em #e9cbd3, 35em -2em #d8c1e0, 3em 14em #e8cde0, 12em 8em #fff, 49em 7em #fff; }
  .sun { position: absolute; width: 62%; aspect-ratio: 1; left: 19%; top: 16%; border-radius: 50%; background: linear-gradient(#fff1bc, #ffc8ab 43%, #ee93be 78%); mask-image: linear-gradient(to bottom, black 0 46%, transparent 46% 48%, black 48% 56%, transparent 56% 59%, black 59% 66%, transparent 66% 70%, black 70% 75%, transparent 75% 80%, black 80% 84%, transparent 84% 90%, black 90% 93%, transparent 93%); }
  .horizon { position: absolute; inset: 76% 0 0; perspective: 13em; background: #45315e; border-top: .55em solid #ed9ed4; }
  .grid { position: absolute; inset: -90% -90% -110%; transform: rotateX(62deg); background-image: linear-gradient(#dd90c4 .42em, transparent .42em), linear-gradient(90deg,#dd90c4 .42em,transparent .42em); background-size: 7em 3.4em; }
  .screen-logo { position: absolute; width: auto; height: 90%; bottom: 0; left: 50%; transform: translateX(-50%); filter: drop-shadow(.55em .35em #302449) drop-shadow(-.32em -.3em #fbe6c7); }
  .chin { position: absolute; inset: auto 8% 6%; display: flex; align-items: center; gap: 2em; }
  .mark { font: 2.4em/1 'PC Senior',monospace; color: #585666; }
  .vents, .base-vents { background: repeating-linear-gradient(90deg, #555265 0 0.7em, #f7efe1 .7em 1em, transparent 1em 1.7em); }
  .vents { width: 9em; height: 2.1em; margin-left: auto; }
  .led { width: 2em; height: 1.3em; background: #b9ffc0; box-shadow: -.45em -.45em #6b6a72; }
  .stand { position: absolute; left: 33%; right: 33%; bottom: 12%; height: 14%; border-inline: .9em solid var(--ink); background: linear-gradient(#49465b, #ada5a8 66%, #e3d9cd 68%); }
  .base { position: absolute; inset: 85% 0 0; background: #c8c2bf; border: 1em solid var(--ink); box-shadow: inset .9em 1.2em #fff3e5, inset -1em -1em #898394; }
  .base-vents { position: absolute; left: 6%; width: 22%; height: 38%; top: 35%; }
  .drive { position: absolute; right: 15%; width: 27%; top: 36%; height: 1.2em; background: #3b394d; box-shadow: 0 .6em #f6eee2; }
  .switch { position: absolute; right: 5%; top: 28%; width: 3.2em; height: 3.2em; border: .6em solid #625c6c; background: #e5d9ce; }
  .foot { position: absolute; top: 100%; width: 12%; height: 3%; background: var(--ink); }
  .left { left: 8%; } .right { right: 8%; }
  .outside { position: absolute; background: #f8eeb2; }
  .s1 { width: 7%; top: 2%; right: 0; }
  .s2 { width: 4%; top: 63%; left: 0; background: #f7bcdf; }
  .s3 { width: 3%; top: 85%; right: 0; background: #a9f8ef; }
</style>
