<script lang="ts">
  import { paint, type Hit } from '../lib/effects'
  import { describe, codeForDom } from '../lib/keycodes'
  import { HEIGHT, KEYS, SCREEN, WIDTH, type Key } from '../lib/layout'
  import { kb } from '../lib/state.svelte'
  import { spring, theme } from '../lib/theme.svelte'

  let { down, mode, onscreen, onkey }: { down: string[]; mode: string; onscreen: () => void; onkey: () => void } = $props()

  let board: HTMLElement
  let canvas: HTMLCanvasElement
  let now = $state(new Date())
  const hits: Hit[] = []
  const seconds = () => performance.now() / 1000

  const accent = (k: Key) => (k.row === 0 && k.col === 0) || (k.row === 3 && k.col === 12)
  const pressed = $derived(new Set(down.map(codeForDom)))

  $effect(() => {
    for (const k of KEYS) if (pressed.has(kb.code(k.row, k.col, 0))) hit(k)
  })
  $effect(() => {
    const timer = setInterval(() => (now = new Date()), 1000)
    return () => clearInterval(timer)
  })

  // The lighting preview runs only while the keyboard is lit and the window is visible.
  $effect(() => {
    const rgb = kb.rgb
    if (!rgb?.effect || !rgb.brightness) {
      canvas.getContext('2d')!.clearRect(0, 0, canvas.width, canvas.height)
      return
    }
    let frame = requestAnimationFrame(function draw() {
      paint(canvas.getContext('2d')!, 12, rgb, seconds(), hits)
      frame = requestAnimationFrame(draw)
    })
    return () => cancelAnimationFrame(frame)
  })

  // Changing the layer sends a ripple of keypresses across the board.
  let shownLayer = kb.layer
  $effect(() => {
    if (kb.layer === shownLayer) return
    const dir = kb.layer > shownLayer ? 1 : -1
    shownLayer = kb.layer
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return
    const { ms, easing } = spring(theme.t)
    board.querySelectorAll<HTMLElement>('.cap').forEach((el, i) => {
      const x = KEYS[i]!.x
      el.animate([{ transform: `translateY(${theme.t.travel * 1.6}px)` }, { transform: 'none' }], {
        duration: ms,
        easing,
        delay: (dir > 0 ? x : WIDTH - x) * theme.t.stagger,
        fill: 'backwards',
      })
    })
  })

  function hit(k: Key) {
    hits.push({ x: k.x + k.w / 2, y: k.y + 0.5, at: seconds() })
    if (hits.length > 24) hits.shift()
  }

  function pick(k: Key) {
    onkey()
    hit(k)
    kb.selected = { row: k.row, col: k.col }
  }

  const time = $derived(now.toLocaleTimeString('ja-JP', { hour: '2-digit', minute: '2-digit' }))
</script>

<div class="fit">
  <div class="case" class:lit={!!kb.rgb?.effect}>
    <div class="board" bind:this={board} style:aspect-ratio="{WIDTH} / {HEIGHT}">
      <canvas bind:this={canvas} width={WIDTH * 12} height={HEIGHT * 12}></canvas>
      {#each KEYS as k (`${k.row},${k.col}`)}
        {@const eff = kb.effective(k.row, k.col)}
        {@const label = describe(eff.code)}
        <button
          class="key"
          class:mod={k.mod}
          class:accent={accent(k)}
          class:inherited={eff.inherited}
          class:selected={kb.selected?.row === k.row && kb.selected.col === k.col}
          class:down={pressed.has(kb.code(k.row, k.col, 0))}
          style="--x:{k.x};--y:{k.y};--w:{k.w}"
          title={label.name}
          aria-label={label.name}
          tabindex={mode === 'keys' ? 0 : -1}
          onpointerdown={() => hit(k)}
          onclick={() => pick(k)}
        >
          <span class="cap">
            <span class="top" class:center={theme.shown.legendPlace === 'center'}>
              <b class:word={label.cap.length > 3} class:long={label.cap.length > 5}>{label.cap}</b>
              {#if label.sub}<small>{label.sub}</small>{/if}
            </span>
            {#if kb.edited(k.row, k.col)}<i class="dot"></i>{/if}
          </span>
        </button>
      {/each}
      <button class="key lcd" style="--x:{SCREEN.x};--y:{SCREEN.y};--w:{SCREEN.w}" aria-label="ディスプレイ" onclick={onscreen}>
        <span class="glass num">
          <b>{time}</b>
          <small>{kb.readings?.gpuTemp ?? '--'}° {kb.readings?.cpuLoad ?? '--'}%</small>
        </span>
      </button>
    </div>
  </div>
</div>

<style>
  .fit {
    container: fit / size;
    display: grid;
    place-items: center;
    min-height: 0;
  }
  .case {
    --board: min(100cqw - 2 * var(--bezel), (100cqh - 2 * var(--bezel)) * 2.56);
    width: calc(var(--board) + 2 * var(--bezel));
    padding: var(--bezel);
    border-radius: calc(var(--bezel) * 0.5 + var(--key-radius) + 4px);
    background: linear-gradient(var(--light), oklch(from var(--case) calc(l + 0.05) c h), var(--case) 60%);
    box-shadow:
      inset 0 1px 0 oklch(1 0 0 / 0.25),
      inset 0 0 0 1px oklch(0 0 0 / 0.12),
      0 2px 3px oklch(0 0 0 / calc(var(--shadow) * 0.5)),
      0 22px 44px -14px oklch(0 0 0 / var(--shadow));
  }
  .board {
    --u: calc(var(--board) / 16);
    position: relative;
    width: 100%;
    border-radius: var(--key-radius);
    background: oklch(from var(--case) calc(l - 0.14) c h);
    box-shadow:
      0 0 0 5px oklch(from var(--case) calc(l - 0.14) c h),
      inset 0 2px 8px oklch(0 0 0 / 0.35);
  }
  .lit .board {
    background: oklch(from var(--case) calc(min(l, 0.36) - 0.14) c h);
    box-shadow:
      0 0 0 5px oklch(from var(--case) calc(min(l, 0.36) - 0.14) c h),
      inset 0 2px 8px oklch(0 0 0 / 0.5);
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    filter: blur(6px) saturate(1.2);
  }
  .key {
    --cap: var(--alpha);
    --cap-ink: var(--alpha-ink);
    position: absolute;
    left: calc(var(--x) * var(--u));
    top: calc(var(--y) * var(--u));
    width: calc(var(--w) * var(--u));
    height: var(--u);
    padding: calc(var(--gap) / 2);
    outline: 0;
  }
  .mod {
    --cap: var(--mod);
    --cap-ink: var(--mod-ink);
  }
  .accent {
    --cap: var(--accent);
    --cap-ink: var(--accent-ink);
  }
  .cap {
    position: relative;
    display: block;
    height: 100%;
    border-radius: var(--key-radius);
    background: linear-gradient(to bottom, oklch(from var(--cap) calc(l - 0.04) c h), oklch(from var(--cap) calc(l - 0.17) c h));
    box-shadow: 0 2px 3px oklch(0 0 0 / var(--shadow));
    transition: transform var(--spring-ms) var(--spring);
  }
  .top {
    position: absolute;
    inset: 1px calc(var(--skirt) * 0.7) var(--skirt);
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: calc(var(--u) * 0.06) calc(var(--u) * 0.1);
    overflow: hidden;
    border-radius: max(2px, calc(var(--key-radius) - 1px));
    background: linear-gradient(
      var(--light),
      oklch(from var(--cap) calc(l + 0.06 * var(--dish)) c h),
      var(--cap) 45%,
      oklch(from var(--cap) calc(l - 0.12 * var(--dish)) c h)
    );
    box-shadow: inset 0 1px 0 oklch(1 0 0 / calc(0.1 + 0.4 * var(--dish)));
    color: var(--cap-ink);
    font-family: var(--legend-font), 'Noto Sans JP', sans-serif;
    font-weight: var(--legend-weight);
    line-height: 1.15;
    text-align: left;
    white-space: nowrap;
  }
  .top.center {
    align-items: center;
    justify-content: center;
    padding: 0;
  }
  .top b {
    --size: calc(var(--legend-size) / 62 * var(--u));
    font: inherit;
    font-size: var(--size);
  }
  .top .word {
    font-size: calc(var(--size) * 0.78);
  }
  .top .long {
    font-size: calc(var(--size) * 0.62);
  }
  .top small {
    font-size: calc(var(--legend-size) / 62 * var(--u) * 0.62);
    opacity: 0.75;
  }
  .inherited .top b,
  .inherited .top small {
    opacity: 0.32;
  }
  .key:hover .cap {
    transform: translateY(-1.5px);
  }
  .key:active .cap,
  .key.down .cap {
    transform: translateY(var(--travel));
    transition-duration: 0.05s;
    transition-timing-function: ease-out;
  }
  .selected .cap,
  .key:focus-visible .cap {
    outline: 3px solid var(--accent);
    outline-offset: 1px;
  }
  .accent.selected .cap,
  .accent:focus-visible .cap {
    outline-color: var(--alpha);
  }
  .selected {
    z-index: 1;
  }
  .dot {
    position: absolute;
    top: 5px;
    right: calc(var(--skirt) * 0.7 + 4px);
    width: 8px;
    height: 8px;
    border-radius: 4px;
    background: var(--accent);
    box-shadow: 0 0 0 1.5px var(--cap);
  }
  .accent .dot {
    background: var(--accent-ink);
  }
  .glass {
    display: grid;
    align-content: center;
    justify-items: center;
    height: 100%;
    border-radius: calc(100% * 18 / 320) / calc(100% * 18 / 172);
    background: #07090b;
    box-shadow: inset 0 0 0 1px oklch(1 0 0 / 0.16);
    color: #fff;
    line-height: 1.2;
    font-family: 'Hanken Grotesk Variable', sans-serif;
  }
  .glass b {
    font-size: calc(var(--u) * 0.27);
    font-weight: 600;
  }
  .glass small {
    font-size: calc(var(--u) * 0.15);
    opacity: 0.8;
  }
  .lcd:focus-visible .glass,
  .lcd:hover .glass {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
</style>
