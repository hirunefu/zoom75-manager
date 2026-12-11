<script lang="ts">
  /** A slider whose label can be dragged to scrub. Shift makes it fine, a double click on the label resets. */
  type Props = {
    label: string
    value: number
    min: number
    max: number
    step?: number
    unit?: string
    reset?: number
    track?: string
    onstart?: () => void
    onchange: (v: number) => void
  }
  let { label, value, min, max, step = 1, unit = '', reset, track, onstart, onchange }: Props = $props()

  let scrub: { x: number; from: number } | null = null
  const decimals = $derived(`${step}`.split('.')[1]?.length ?? 0)
  const tidy = (v: number) => +Math.min(max, Math.max(min, Math.round(v / step) * step)).toFixed(decimals)
  const set = (v: number) => Number.isFinite(v) && onchange(tidy(v))

  function down(e: PointerEvent & { currentTarget: HTMLElement }) {
    onstart?.()
    scrub = { x: e.clientX, from: value }
    e.currentTarget.setPointerCapture(e.pointerId)
  }
  function drag(e: PointerEvent) {
    if (scrub) set(scrub.from + ((e.clientX - scrub.x) / (e.shiftKey ? 1600 : 220)) * (max - min))
  }
</script>

<div class="slider">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <span class="label" class:changed={reset !== undefined && value !== reset} title="横にドラッグで調整、Shiftで細かく、ダブルクリックで元の値" onpointerdown={down} onpointermove={drag} onpointerup={() => (scrub = null)} onpointercancel={() => (scrub = null)} ondblclick={() => reset !== undefined && set(reset)}>{label}</span>
  <input type="range" aria-label={label} {min} {max} {step} {value} style:--track={track ?? 'var(--line)'} style:--at="{((value - min) / (max - min)) * 100}%" class:plain={!track} onpointerdown={() => onstart?.()} onkeydown={() => onstart?.()} oninput={(e) => set(e.currentTarget.valueAsNumber)} />
  <span class="value num"><input type="number" aria-label="{label}の値" {min} {max} {step} {value} onfocus={() => onstart?.()} onchange={(e) => set(e.currentTarget.valueAsNumber)} />{unit}</span>
</div>

<style>
  .slider {
    display: grid;
    grid-template-columns: 88px minmax(60px, 1fr) 64px;
    align-items: center;
    gap: 10px;
    min-height: calc(26px * var(--d));
  }
  .label {
    cursor: ew-resize;
    white-space: nowrap;
    touch-action: none;
  }
  .label.changed {
    text-decoration: underline 2px var(--accent);
    text-underline-offset: 4px;
  }
  input[type='range'] {
    appearance: none;
    width: 100%;
    height: 20px;
    margin: 0;
    background: none;
  }
  input[type='range']::-webkit-slider-runnable-track {
    height: 8px;
    border-radius: 4px;
    background: var(--track);
  }
  .plain::-webkit-slider-runnable-track {
    background: linear-gradient(to right, var(--ink) var(--at), var(--line) var(--at)) !important;
    height: 3px !important;
  }
  input[type='range']::-webkit-slider-thumb {
    appearance: none;
    width: 14px;
    height: 18px;
    margin-top: -5px;
    border-radius: 5px;
    background: var(--panel);
    border: 2px solid var(--ink);
    transition: transform var(--spring-ms) var(--spring);
  }
  .plain::-webkit-slider-thumb {
    margin-top: -8px !important;
  }
  input[type='range']:active::-webkit-slider-thumb {
    transform: scale(1.2);
  }
  .value {
    display: flex;
    align-items: baseline;
    justify-content: flex-end;
    color: var(--muted);
  }
  input[type='number'] {
    appearance: textfield;
    width: 46px;
    padding: 1px 3px;
    border: 0;
    border-radius: 4px;
    background: none;
    color: var(--ink);
    text-align: right;
    user-select: text;
  }
  input[type='number']:hover {
    background: var(--field);
  }
  input::-webkit-inner-spin-button {
    display: none;
  }
</style>
