<script lang="ts">
  import { listen } from '@tauri-apps/api/event'
  import { onMount } from 'svelte'
  import { api } from '../lib/api'
  import { decode, draw, H, MAX_FRAMES, pixels, reach, W } from '../lib/picture'
  import { kb } from '../lib/state.svelte'
  import Slider from './Slider.svelte'

  let canvas: HTMLCanvasElement
  let picker: HTMLInputElement
  let frames = $state.raw<ImageBitmap[]>([])
  let name = $state('')
  let zoom = $state(1)
  let x = $state(0)
  let y = $state(0)
  let speed = $state(5)
  let over = $state(false)
  let sent = $state<number | null>(null)
  let held: { x: number; y: number } | null = null

  const seconds = $derived(frames.length * 50)

  onMount(() => {
    const off = listen<number>('transfer', (e) => sent !== null && (sent = e.payload))
    return () => void off.then((f) => f())
  })

  $effect(() => {
    if (!frames.length) return
    const g = canvas.getContext('2d')!
    let i = 0
    draw(g, frames[0]!, { zoom, x, y })
    if (frames.length < 2) return
    const timer = setInterval(() => draw(g, frames[++i % frames.length]!, { zoom, x, y }), (11 - speed) * 40)
    return () => clearInterval(timer)
  })

  async function open(file: File | undefined) {
    if (!file) return
    try {
      frames = await decode(file)
      name = file.name
      zoom = 1
      x = y = 0
    } catch {
      kb.say('この画像は開けませんでした。PNG、JPEG、GIF、WebPを試してください', true)
    }
  }

  function place(nx: number, ny: number) {
    const limit = reach(frames[0]!, zoom)
    x = Math.min(limit.x, Math.max(-limit.x, nx))
    y = Math.min(limit.y, Math.max(-limit.y, ny))
  }

  function drag(e: PointerEvent & { currentTarget: HTMLElement }) {
    if (!held) return
    const scale = W / e.currentTarget.clientWidth
    place(x + (e.clientX - held.x) * scale, y + (e.clientY - held.y) * scale)
    held = { x: e.clientX, y: e.clientY }
  }

  async function send() {
    sent = 0
    const done = await kb.attempt(async () => {
      await api.sendPicture(pixels(frames, { zoom, x, y }), speed)
      return true
    })
    sent = null
    if (done) kb.say('ディスプレイに送りました')
  }

  async function restore() {
    const done = await kb.attempt(async () => {
      await api.restorePicture()
      return true
    })
    if (done) kb.say('はじめの画面に戻しました')
  }
</script>

<div class="picture">
  <div
    class="stage"
    class:over
    class:ready={frames.length}
    role="presentation"
    ondragover={(e) => (e.preventDefault(), (over = true))}
    ondragleave={() => (over = false)}
    ondrop={(e) => (e.preventDefault(), (over = false), open(e.dataTransfer?.files[0]))}
    onpointerdown={(e) => frames.length && ((held = { x: e.clientX, y: e.clientY }), e.currentTarget.setPointerCapture(e.pointerId))}
    onpointermove={drag}
    onpointerup={() => (held = null)}
    onpointercancel={() => (held = null)}
  >
    <canvas bind:this={canvas} width={W} height={H}></canvas>
    {#if !frames.length}<button onclick={() => picker.click()}>ここに画像かGIFをドロップ<br />またはクリックして選ぶ</button>{/if}
  </div>
  <div class="stack">
    <input bind:this={picker} type="file" accept="image/*" hidden onchange={(e) => (open(e.currentTarget.files?.[0]), (e.currentTarget.value = ''))} />
    {#if frames.length}
      <div class="row">
        <h2 class="grow name">{name}</h2>
        <button class="btn" disabled={sent !== null} onclick={() => picker.click()}>別の画像</button>
      </div>
      <Slider label="拡大" min={1} max={4} step={0.01} unit="倍" value={zoom} reset={1} onchange={(v) => ((zoom = v), place(x, y))} />
      {#if frames.length > 1}<Slider label="再生の速さ" min={1} max={10} value={speed} reset={5} onchange={(v) => (speed = v)} />{/if}
      <p>
        画像をドラッグして位置を決めます。右端の1ピクセルは実機では見えないため、プレビューでも隠しています。{#if frames.length > 1}動く画像は{MAX_FRAMES}コマまでに間引きます（いま{frames.length}コマ）。{/if}Bluetoothで送るため、およそ{seconds < 60 ? `${seconds}秒` : `${Math.round(seconds / 60)}分`}かかります。
      </p>
      {#if sent === null}
        <div class="row">
          <button class="btn main" disabled={kb.busy} onclick={send}>ディスプレイに送る</button>
          <button class="btn" disabled={kb.busy} onclick={restore}>はじめの画面に戻す</button>
        </div>
      {:else}
        <div class="row num">
          <progress class="grow" max="1" value={sent || undefined}></progress>
          {sent ? `${Math.round(sent * 100)}%` : 'ディスプレイを探しています'}
        </div>
        <p>終わるまで、キーボードの電源を切らないでください。</p>
      {/if}
    {:else}
      <h2>好きな画像をディスプレイに映す</h2>
      <p>PNG、JPEG、GIF、WebPを使えます。ディスプレイの大きさ（{W}×{H}）に合わせて切り抜きます。</p>
      <div><button class="btn" disabled={kb.busy} onclick={restore}>はじめの画面に戻す</button></div>
    {/if}
  </div>
</div>

<style>
  .picture {
    display: grid;
    grid-template-columns: auto 480px;
    justify-content: start;
    gap: 36px;
    min-height: 0;
  }
  .stage {
    position: relative;
    height: 100%;
    max-height: 258px;
    aspect-ratio: 320 / 172;
    /* The real screen's corners, 18 of its pixels. */
    border-radius: calc(100% * 18 / 320) / calc(100% * 18 / 172);
    overflow: hidden;
    background: #07090b;
    box-shadow: 0 0 0 5px #15181b, 0 6px 18px oklch(0 0 0 / 0.25);
    color: #fff;
    touch-action: none;
  }
  .stage.ready {
    cursor: grab;
  }
  .stage.ready:active {
    cursor: grabbing;
  }
  .stage.over {
    box-shadow: 0 0 0 5px var(--accent);
  }
  .stage canvas {
    width: 100%;
    height: 100%;
    display: block;
  }
  /* On the real screen the last column cannot be seen. */
  .stage.ready::after {
    content: '';
    position: absolute;
    inset: 0 0 0 auto;
    width: calc(100% / 320);
    background: #15181b;
  }
  .stage button {
    position: absolute;
    inset: 0;
    width: 100%;
    line-height: 1.8;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  progress {
    accent-color: var(--accent);
    height: 10px;
  }
</style>
