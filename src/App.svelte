<script lang="ts">
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { onMount } from 'svelte'
  import type { Readings } from './lib/api'
  import { codeForDom } from './lib/keycodes'
  import { KEYS } from './lib/layout'
  import { kb } from './lib/state.svelte'
  import { cssText, theme } from './lib/theme.svelte'
  import Board from './ui/Board.svelte'
  import Keys from './ui/Keys.svelte'
  import Light from './ui/Light.svelte'
  import Macros from './ui/Macros.svelte'
  import Profiles from './ui/Profiles.svelte'
  import Screen from './ui/Screen.svelte'
  import Studio from './ui/Studio.svelte'

  const MODES = [
    { id: 'keys', title: '配列', panel: Keys },
    { id: 'light', title: 'ライト', panel: Light },
    { id: 'screen', title: 'ディスプレイ', panel: Screen },
    { id: 'macros', title: 'マクロ', panel: Macros },
    { id: 'profiles', title: '保存', panel: Profiles },
    { id: 'studio', title: '見た目', panel: Studio },
  ] as const
  type Mode = (typeof MODES)[number]['id']

  let mode = $state<Mode>('keys')
  let capture = $state(false)
  let down = $state<string[]>([])
  const Panel = $derived(MODES.find((m) => m.id === mode)!.panel)
  const pending = $derived(kb.changeCount + (kb.macrosChanged ? 1 : 0))
  const win = getCurrentWindow()

  const styles = document.head.appendChild(document.createElement('style'))
  $effect(() => {
    styles.textContent = cssText(theme.shown)
  })

  onMount(() => {
    void theme.load()
    void kb.load()
    const timer = setInterval(() => void kb.watch(), 3000)
    const off = listen<Readings>('readings', (e) => (kb.readings = e.payload))
    return () => {
      clearInterval(timer)
      void off.then((f) => f())
    }
  })

  function go(to: Mode) {
    mode = to
    capture = false
    if (to !== 'keys') kb.selected = null
  }

  const typing = (e: Event) => e.target instanceof Element && e.target.matches('input:not([type=range],[type=checkbox]), textarea, select')

  /** Moves the selection to the nearest key in a direction. */
  function move(dx: number, dy: number) {
    const from = KEYS.find((k) => k.row === kb.selected?.row && k.col === kb.selected?.col)
    if (!from) return
    const cx = from.x + from.w / 2
    const score = (k: (typeof KEYS)[number]) => {
      const x = k.x + k.w / 2 - cx
      const y = k.y - from.y
      const ahead = x * dx + y * dy
      return ahead > 0.4 ? ahead + 3 * Math.abs(x * dy + y * dx) : Infinity
    }
    const best = KEYS.reduce((a, b) => (score(b) < score(a) ? b : a))
    if (score(best) < Infinity) kb.selected = { row: best.row, col: best.col }
  }

  const ARROWS: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }

  function keydown(e: KeyboardEvent) {
    if (!down.includes(e.code)) down.push(e.code)
    if (e.ctrlKey && e.shiftKey && e.code === 'Digit0') {
      theme.mark()
      theme.t.css = ''
      theme.save()
      return
    }
    if (capture && kb.selected) {
      const code = codeForDom(e.code)
      if (code === undefined) return
      e.preventDefault()
      kb.assign(kb.selected, code)
      capture = false
      return
    }
    if (typing(e) || e.defaultPrevented) return
    if (e.ctrlKey && (e.code === 'KeyZ' || e.code === 'KeyY')) {
      e.preventDefault()
      const back = e.code === 'KeyZ' && !e.shiftKey
      if (mode === 'studio') theme.step(back ? -1 : 1)
      else if (back) kb.undo()
      else kb.redo()
    } else if (e.ctrlKey && e.code === 'KeyS') {
      e.preventDefault()
      if (pending && !kb.busy) void kb.write()
    } else if (e.code === 'Escape') {
      kb.selected = null
    } else if (kb.selected && ARROWS[e.code]) {
      e.preventDefault()
      move(...ARROWS[e.code]!)
    }
  }
  const keyup = (e: KeyboardEvent) => (down = down.filter((c) => c !== e.code))

  const LINKS = { connecting: '接続中', online: 'USB接続', offline: '未接続' }
</script>

<svelte:window onkeydown={keydown} onkeyup={keyup} onblur={() => (down = [])} oncontextmenu={(e) => typing(e) || e.preventDefault()} />

<div class="app">
  <header data-tauri-drag-region>
    <div class="left" data-tauri-drag-region>
      <span class="brand" data-tauri-drag-region>ZOOM75</span>
      <div role="status">
        {#if kb.notice}<span class="notice" class:bad={kb.notice.bad}>{kb.notice.text}</span>{/if}
      </div>
    </div>
    <nav>
      {#each MODES as m (m.id)}
        <button aria-current={mode === m.id ? 'page' : undefined} onclick={() => go(m.id)}>{m.title}</button>
      {/each}
    </nav>
    <div class="right" data-tauri-drag-region>
      <span class="link {kb.link}"><i></i>{LINKS[kb.link]}</span>
      <button class="win" aria-label="最小化" onclick={() => win.minimize()}><svg viewBox="0 0 10 10"><path d="M0 5h10" /></svg></button>
      <button class="win" aria-label="最大化" onclick={() => win.toggleMaximize()}><svg viewBox="0 0 10 10"><path d="M.5.5h9v9h-9z" /></svg></button>
      <button class="win close" aria-label="閉じる" onclick={() => win.close()}><svg viewBox="0 0 10 10"><path d="m0 0 10 10M10 0 0 10" /></svg></button>
    </div>
  </header>

  <main>
    <div class="layers" role="group" aria-label="レイヤー">
      <span>レイヤー</span>
      {#each { length: 6 }, l}
        <button aria-pressed={kb.layer === l} class:edited={kb.layerEdited(l)} onclick={() => (kb.layer = l)}>{l}</button>
      {/each}
    </div>
    <Board {down} {mode} onscreen={() => go('screen')} onkey={() => mode !== 'keys' && mode !== 'studio' && go('keys')} />
    {#if kb.link === 'offline'}
      <div class="float">ZOOM75が見つかりません。USBケーブルをつなぐと自動で読み込みます。</div>
    {:else if pending}
      <div class="float">
        <span class="num">{kb.changeCount ? `${kb.changeCount}個のキーを変更` : 'マクロを変更'}（未書き込み）</span>
        <button class="btn" disabled={!kb.canUndo} onclick={() => kb.undo()}>戻す</button>
        <button class="btn" onclick={() => kb.discard()}>すべて取り消す</button>
        <button class="btn main" disabled={kb.busy} onclick={() => kb.write()}>{kb.busy ? '書き込み中' : 'キーボードに書き込む'}</button>
      </div>
    {/if}
  </main>

  <section class="dock">
    <Panel bind:capture />
  </section>

</div>

<style>
  .app {
    height: 100%;
    display: grid;
    grid-template: auto minmax(0, 1fr) auto / minmax(0, 1fr);
  }
  header {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    height: 48px;
    padding-left: 22px;
  }
  .left {
    display: flex;
    align-items: center;
    gap: 18px;
    padding-right: 18px;
  }
  .brand {
    font: 700 15px var(--legend-font), sans-serif;
    letter-spacing: -0.01em;
  }
  nav {
    display: flex;
    gap: 2px;
  }
  nav button {
    padding: 5px 14px;
    border-radius: var(--ui-radius);
    color: var(--muted);
    font-weight: 560;
    transition: color 0.15s;
  }
  nav button:hover {
    color: var(--ink);
  }
  nav button[aria-current] {
    background: var(--ink);
    color: var(--desk);
  }
  .right {
    display: flex;
    justify-content: flex-end;
    align-self: stretch;
  }
  .link {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-right: 14px;
    color: var(--muted);
  }
  .link i {
    width: 8px;
    height: 8px;
    border-radius: 4px;
    border: 2px solid currentColor;
  }
  .link.online i {
    border: 0;
    background: oklch(0.68 0.17 150);
  }
  .win {
    width: 46px;
    display: grid;
    place-items: center;
  }
  .win svg {
    width: 10px;
    fill: none;
    stroke: currentColor;
  }
  .win:hover {
    background: color-mix(in oklab, var(--ink) 10%, transparent);
  }
  .close:hover {
    background: #c42b1c;
    color: #fff;
  }
  main {
    position: relative;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 14px;
    padding: 4px 40px 62px;
    min-height: 0;
  }
  .layers {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 3px;
    color: var(--muted);
  }
  .layers span {
    margin-right: 8px;
  }
  .layers button {
    position: relative;
    width: 30px;
    height: 28px;
    border-radius: var(--ui-radius);
    font-weight: 600;
  }
  .layers button:hover {
    background: color-mix(in oklab, var(--ink) 8%, transparent);
  }
  .layers button[aria-pressed='true'] {
    background: var(--accent);
    color: var(--accent-ink);
  }
  .layers .edited::after {
    content: '';
    position: absolute;
    top: 2px;
    right: 2px;
    width: 6px;
    height: 6px;
    border-radius: 3px;
    background: currentColor;
  }
  .float {
    position: absolute;
    bottom: 12px;
    left: 50%;
    translate: -50%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 6px 6px 16px;
    min-height: 44px;
    border-radius: calc(var(--ui-radius) + 6px);
    background: var(--panel);
    box-shadow: 0 1px 2px oklch(0 0 0 / 0.14), 0 10px 28px oklch(0 0 0 / 0.16);
    white-space: nowrap;
    animation: rise var(--spring-ms) var(--spring);
  }
  .float:not(:has(button)) {
    padding-right: 16px;
  }
  .float span {
    margin-right: 10px;
  }
  .dock {
    height: calc(300px * (0.6 + 0.4 * var(--d)));
    background: var(--panel);
    border-top: 1px solid var(--line);
    min-height: 0;
  }
  .notice {
    display: block;
    padding: 4px 12px;
    line-height: 1.35;
    border-radius: var(--ui-radius);
    background: var(--ink);
    color: var(--desk);
    font-weight: 560;
    animation: drop var(--spring-ms) var(--spring);
  }
  .notice.bad {
    background: oklch(0.5 0.19 27);
    color: #fff;
  }
  @keyframes rise {
    from {
      transform: translateY(30px);
      opacity: 0;
    }
  }
  @keyframes drop {
    from {
      transform: translateY(-30px);
      opacity: 0;
    }
  }
</style>
