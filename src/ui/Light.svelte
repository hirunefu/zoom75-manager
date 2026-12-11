<script lang="ts">
  import { EFFECTS, REACTIVE } from '../lib/effects'
  import { kb } from '../lib/state.svelte'
  import Slider from './Slider.svelte'

  let { capture = $bindable(false) }: { capture?: boolean } = $props()

  const pct = (v: number) => Math.round((v / 255) * 100)
  const byte = (v: number) => Math.round((v / 100) * 255)

  function pad(e: PointerEvent & { currentTarget: HTMLElement }) {
    if (!e.buttons) return
    e.currentTarget.setPointerCapture(e.pointerId)
    const r = e.currentTarget.getBoundingClientRect()
    const at = (v: number) => Math.round(Math.min(1, Math.max(0, v)) * 255)
    kb.setRgb({ hue: at((e.clientX - r.left) / r.width), saturation: at(1 - (e.clientY - r.top) / r.height) })
  }
</script>

{#if kb.rgb}
  {@const c = kb.rgb}
  <div class="light">
    <div class="effects scroll">
      {#each EFFECTS as name, i (i)}
        <button aria-pressed={c.effect === i} onclick={() => kb.setRgb({ effect: i })}>{name}</button>
      {/each}
    </div>
    <div class="pad" role="presentation" onpointerdown={pad} onpointermove={pad}>
      <i style="left:{(c.hue / 255) * 100}%;top:{100 - (c.saturation / 255) * 100}%;background:hsl({(c.hue / 255) * 360} 100% {100 - (c.saturation / 255) * 50}%)"></i>
    </div>
    <div class="stack">
      <Slider label="明るさ" value={pct(c.brightness)} min={0} max={100} unit="%" onchange={(v) => kb.setRgb({ brightness: byte(v) })} />
      <Slider label="速さ" value={pct(c.speed)} min={0} max={100} unit="%" onchange={(v) => kb.setRgb({ speed: byte(v) })} />
      <Slider label="色相" value={Math.round((c.hue / 255) * 360)} min={0} max={360} unit="°" track="linear-gradient(to right in hsl longer hue, red, red)" onchange={(v) => kb.setRgb({ hue: Math.round((v / 360) * 255) })} />
      <Slider label="彩度" value={pct(c.saturation)} min={0} max={100} unit="%" track="linear-gradient(to right, #fff, hsl({(c.hue / 255) * 360} 100% 50%))" onchange={(v) => kb.setRgb({ saturation: byte(v) })} />
      <p>{REACTIVE(c.effect) ? 'キーを打つと光る効果です。' : ''}変更はすぐキーボードに表れます。保存しないと、電源を切ったときに元へ戻ります。</p>
      <div class="row">
        <button class="btn" disabled={!kb.rgbChanged} onclick={() => kb.revertRgb()}>元に戻す</button>
        <button class="btn main" disabled={!kb.rgbChanged || kb.busy} onclick={() => kb.saveRgb()}>キーボードに保存</button>
      </div>
    </div>
  </div>
{:else}
  <p class="none">キーボードをつなぐと、ここでライトを調整できます。</p>
{/if}

<style>
  .light {
    height: 100%;
    display: grid;
    grid-template-columns: minmax(0, 1.3fr) minmax(200px, 0.8fr) minmax(320px, 0.9fr);
    gap: 28px;
    padding: calc(16px * var(--d)) calc(22px * var(--d));
  }
  .effects {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    grid-auto-rows: max-content;
    align-content: start;
    gap: 2px;
  }
  .effects button {
    padding: 5px 10px;
    border-radius: var(--ui-radius);
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .effects button:hover {
    background: var(--field);
  }
  .effects button[aria-pressed='true'] {
    background: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
  }
  .pad {
    position: relative;
    border-radius: var(--ui-radius);
    background: linear-gradient(to top, #fff, transparent), linear-gradient(to right in hsl longer hue, red, red);
    cursor: crosshair;
    touch-action: none;
  }
  .pad i {
    position: absolute;
    width: 26px;
    height: 26px;
    margin: -13px;
    border-radius: 13px;
    border: 3px solid #fff;
    box-shadow: 0 0 0 1px oklch(0 0 0 / 0.4), 0 2px 8px oklch(0 0 0 / 0.4);
    pointer-events: none;
  }
  .none {
    padding: 24px;
  }
</style>
