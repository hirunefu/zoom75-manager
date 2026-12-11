<script lang="ts">
  import { kb } from '../lib/state.svelte'
  import { COLORWAYS, contrast, cssText, oklch, spring, theme, type Color, type ColorName, type Colorway, type NumberName } from '../lib/theme.svelte'
  import Slider from './Slider.svelte'

  let { capture = $bindable(false) }: { capture?: boolean } = $props()

  let picked = $state<ColorName>('accent')
  let name = $state('')
  let ball = $state(false)

  const COLORS: { id: ColorName; title: string; on?: ColorName }[] = [
    { id: 'desk', title: '背景' }, { id: 'case', title: 'ケース' },
    { id: 'alpha', title: '文字キー' }, { id: 'alphaInk', title: '文字キーの印字', on: 'alpha' },
    { id: 'mod', title: '修飾キー' }, { id: 'modInk', title: '修飾キーの印字', on: 'mod' },
    { id: 'accent', title: '差し色' }, { id: 'accentInk', title: '差し色の印字', on: 'accent' },
  ]
  type Row = [id: NumberName, label: string, min: number, max: number, step: number, unit?: string]
  const CAP: Row[] = [
    ['gap', 'すき間', 0, 12, 0.5, 'px'], ['radius', '角の丸み', 0, 20, 0.5, 'px'], ['skirt', '側面の厚み', 0, 16, 0.5, 'px'], ['dish', 'くぼみ', 0, 1.5, 0.01],
    ['shadow', '影の濃さ', 0, 1, 0.01], ['light', '光の向き', 90, 270, 1, '°'], ['bezel', '枠の太さ', 4, 48, 1, 'px'],
  ]
  const LEGEND: Row[] = [['legendSize', '大きさ', 8, 26, 0.5], ['legendWeight', '太さ', 100, 900, 10]]
  const UI: Row[] = [['uiSize', '文字の大きさ', 11, 17, 0.5, 'px'], ['uiRadius', '角の丸み', 0, 16, 1, 'px'], ['density', '余白', 0.7, 1.4, 0.05], ['contrast', '補足文字の濃さ', 0.6, 1, 0.01]]
  const MOTION: Row[] = [['stiffness', 'ばねの硬さ', 80, 1200, 10], ['damping', '揺れの収まり', 6, 80, 1], ['mass', '重さ', 0.3, 4, 0.1], ['travel', '沈む深さ', 0, 10, 0.5, 'px'], ['stagger', '波の遅れ', 0, 30, 1, 'ms']]

  const curve = $derived(spring(theme.t))
  const path = $derived(curve.points.map((p, i) => `${i ? 'L' : 'M'}${(i / 40) * 200} ${80 - p * 56}`).join(''))

  function edit(change: () => void) {
    change()
    theme.save()
  }
  const mark = () => theme.mark()
  const channel = (i: 0 | 1 | 2, v: number) => edit(() => (theme.t[picked][i] = v))
  const track = (i: 0 | 1 | 2, stops: number[]) =>
    `linear-gradient(to right in oklab, ${stops.map((v) => oklch(theme.t[picked].with(i, v) as Color)).join(',')})`

  async function copy(text: string, what: string) {
    await navigator.clipboard.writeText(text)
    kb.say(`${what}をコピーしました`)
  }

  function paste(e: ClipboardEvent & { currentTarget: HTMLInputElement }) {
    e.preventDefault()
    const ok = theme.paste(e.clipboardData?.getData('text') ?? '')
    kb.say(ok ? 'テーマを読み込みました' : 'テーマのJSONとして読めませんでした', !ok)
  }
</script>

{#snippet sliders(rows: Row[])}
  {#each rows as [id, label, min, max, step, unit] (id)}
    <Slider {label} {min} {max} {step} {unit} value={theme.t[id]} reset={theme.base[id]} onstart={mark} onchange={(v) => edit(() => (theme.t[id] = v))} />
  {/each}
{/snippet}

{#snippet way(c: Colorway, own: boolean)}
  <div class="way row">
    <button class="grow row" aria-pressed={theme.name === c.name} onclick={() => theme.use(c)}>
      <span class="chips">{#each ['case', 'alpha', 'mod', 'accent'] as const as k (k)}<i style:background={oklch(c.tokens[k])}></i>{/each}</span>
      {c.name}
    </button>
    {#if own}<button class="btn" aria-label="{c.name}を削除" onclick={() => theme.drop(c.name)}>✕</button>{/if}
  </div>
{/snippet}

<div class="studio">
  <section class="scroll">
    <h2>配色</h2>
    {#each COLORWAYS as c (c.name)}{@render way(c, false)}{/each}
    {#each theme.mine as c (c.name)}{@render way(c, true)}{/each}
    <form class="row" onsubmit={(e) => (e.preventDefault(), theme.keep(name.trim()), (name = ''))}>
      <input class="field grow" placeholder="名前を付けて残す" maxlength="30" bind:value={name} />
      <button class="btn" disabled={!name.trim() || COLORWAYS.some((c) => c.name === name.trim())}>残す</button>
    </form>
    <button class="btn" disabled={!theme.changed} onpointerdown={() => (theme.comparing = true)} onpointerup={() => (theme.comparing = false)} onpointerleave={() => (theme.comparing = false)}>押している間だけ元と比べる</button>
  </section>

  <section class="scroll">
    <h2>色</h2>
    <div class="colors">
      {#each COLORS as c (c.id)}
        {@const ratio = c.on ? contrast(theme.t[c.id], theme.t[c.on]) : null}
        <button aria-pressed={picked === c.id} onclick={() => (picked = c.id)}>
          <i style:background={oklch(theme.t[c.id])}></i><span class="grow">{c.title}</span>
          {#if ratio}<small class="num" class:low={ratio < 4.5} title="文字と地のコントラスト比。4.5以上が読みやすさの目安">{ratio.toFixed(1)}</small>{/if}
        </button>
      {/each}
    </div>
    <Slider label="明るさ" min={0} max={1} step={0.005} value={theme.t[picked][0]} reset={theme.base[picked][0]} track={track(0, [0, 0.25, 0.5, 0.75, 1])} onstart={mark} onchange={(v) => channel(0, v)} />
    <Slider label="鮮やかさ" min={0} max={0.32} step={0.002} value={theme.t[picked][1]} reset={theme.base[picked][1]} track={track(1, [0, 0.16, 0.32])} onstart={mark} onchange={(v) => channel(1, v)} />
    <Slider label="色相" min={0} max={360} step={1} unit="°" value={theme.t[picked][2]} reset={theme.base[picked][2]} track={track(2, [0, 60, 120, 180, 240, 300, 360])} onstart={mark} onchange={(v) => channel(2, v)} />
  </section>

  <section class="scroll">
    <h2>キーキャップ</h2>
    {@render sliders(CAP)}
  </section>

  <section class="scroll">
    <h2>印字</h2>
    <input class="field" aria-label="印字のフォント" list="fonts" value={theme.t.legendFont} onchange={(e) => (mark(), edit(() => (theme.t.legendFont = e.currentTarget.value)))} />
    {@render sliders(LEGEND)}
    <div class="row">
      {#each [['corner', '左上'], ['center', '中央']] as const as [id, title] (id)}
        <button class="btn grow" class:on={theme.t.legendPlace === id} onclick={() => (mark(), edit(() => (theme.t.legendPlace = id)))}>{title}</button>
      {/each}
    </div>
    <h2>画面の文字</h2>
    <input class="field" aria-label="画面のフォント" list="fonts" value={theme.t.uiFont} onchange={(e) => (mark(), edit(() => (theme.t.uiFont = e.currentTarget.value)))} />
    {@render sliders(UI)}
    <datalist id="fonts">
      {#each ['Hanken Grotesk Variable', 'Martian Mono Variable', 'Segoe UI Variable Display', 'Bahnschrift', 'Cascadia Code', 'Noto Sans JP', 'BIZ UDPGothic', 'Noto Serif JP'] as f (f)}<option value={f}></option>{/each}
    </datalist>
  </section>

  <section class="scroll">
    <h2>動き</h2>
    <button class="spring" aria-label="動きを試す" onclick={() => (ball = !ball)}>
      <svg viewBox="-4 0 208 88" preserveAspectRatio="none"><path class="goal" d="M0 24h200" /><path d={path} /></svg>
      <i class:ball style="transition: left var(--spring-ms) var(--spring)"></i>
      <small class="num">{curve.ms}ms　クリックで試す</small>
    </button>
    {@render sliders(MOTION)}
  </section>

  <section class="css">
    <h2>CSSを直接書く</h2>
    <textarea class="field" spellcheck="false" placeholder={'.cap {\n  border-radius: 50%;\n}'} value={theme.t.css} onfocus={mark} oninput={(e) => edit(() => (theme.t.css = e.currentTarget.value))}></textarea>
    <p>表示が崩れたら Ctrl+Shift+0 で消せます。</p>
    <div class="row">
      <button class="btn grow" onclick={() => copy(cssText(theme.t), 'CSS')}>CSSをコピー</button>
      <button class="btn grow" onclick={() => copy(JSON.stringify(theme.t, null, 2), 'テーマのJSON')}>JSONをコピー</button>
    </div>
    <input class="field" placeholder="ここにJSONを貼り付けて読み込む" value="" onpaste={paste} oninput={(e) => (e.currentTarget.value = '')} />
  </section>
</div>

<style>
  .studio {
    height: 100%;
    display: grid;
    grid-template-columns: 250px repeat(4, 300px) 320px;
    overflow-x: auto;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: calc(7px * var(--d));
    padding: calc(14px * var(--d)) calc(18px * var(--d));
    border-right: 1px solid var(--line);
    min-height: 0;
  }
  section > h2:not(:first-child) {
    margin-top: 10px;
  }
  .way button.row {
    padding: 4px 8px;
    border-radius: var(--ui-radius);
    text-align: left;
    font-weight: 560;
  }
  .way button.row:hover {
    background: var(--field);
  }
  .way button[aria-pressed='true'] {
    background: var(--field);
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .chips {
    display: flex;
    border-radius: 5px;
    overflow: hidden;
    box-shadow: 0 0 0 1px var(--line);
  }
  .chips i {
    width: 14px;
    height: 20px;
  }
  .colors {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 2px;
  }
  .colors button {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 4px 6px;
    border-radius: var(--ui-radius);
    text-align: left;
    font-size: 0.92em;
    white-space: nowrap;
  }
  .colors button:hover {
    background: var(--field);
  }
  .colors button[aria-pressed='true'] {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .colors i {
    flex: none;
    width: 18px;
    height: 18px;
    border-radius: 5px;
    box-shadow: 0 0 0 1px var(--line);
  }
  .colors small.low {
    text-decoration: underline wavy oklch(0.6 0.2 27);
  }
  .spring {
    position: relative;
    flex: none;
    height: 92px;
    border-radius: var(--ui-radius);
    background: var(--field);
  }
  .spring svg {
    position: absolute;
    inset: 0 0 22px;
    width: 100%;
    height: 66px;
    fill: none;
    stroke: var(--ink);
    stroke-width: 2;
  }
  .spring path {
    vector-effect: non-scaling-stroke;
  }
  .goal {
    stroke: var(--line);
  }
  .spring i {
    position: absolute;
    left: 10px;
    bottom: 7px;
    width: 14px;
    height: 14px;
    border-radius: 7px;
    background: var(--accent);
  }
  .spring i.ball {
    left: 45%;
  }
  .spring small {
    position: absolute;
    right: 10px;
    bottom: 3px;
    color: var(--muted);
  }
  textarea {
    flex: 1;
    min-height: 0;
    resize: none;
    font-family: 'Martian Mono Variable', monospace;
    font-size: 0.85em;
  }
  .css p {
    font-size: 0.92em;
  }
</style>
