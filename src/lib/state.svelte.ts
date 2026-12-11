import { SvelteMap } from 'svelte/reactivity'
import { api, type KeyChange, type Layer, type Macro, type Readings, type Rgb, type Snapshot } from './api'
import { BOOT } from './keycodes'
import { KEYS, COVERED } from './layout'

type Edit = { key: string; before: number | undefined; after: number | undefined }[]
export type Spot = { row: number; col: number }

const DRAFT = 'zoom75.draft'
const keyOf = (layer: number, row: number, col: number) => `${layer},${row},${col}`
const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b)

function draft(): [string, number][] {
  try {
    return JSON.parse(localStorage.getItem(DRAFT) ?? '[]')
  } catch {
    return []
  }
}

/** The keyboard as it is, plus key and macro edits not yet written to it. */
class Keyboard {
  link = $state<'connecting' | 'online' | 'offline'>('connecting')
  rgb = $state<Rgb | null>(null)
  macros = $state<Macro[]>([])
  layer = $state(0)
  selected = $state<Spot | null>(null)
  busy = $state(false)
  readings = $state.raw<Readings | null>(null)
  notice = $state<{ text: string; bad: boolean } | null>(null)

  #layers = $state.raw<Layer[]>([])
  #savedRgb = $state.raw<Rgb | null>(null)
  #savedMacros = $state.raw<Macro[]>([])
  #edits = new SvelteMap<string, number>(draft())
  #undo = $state.raw<Edit[]>([])
  #redo = $state.raw<Edit[]>([])
  #noticeTimer = 0
  #rgbTimer = 0
  #rgbSending = false

  changeCount = $derived(this.#edits.size)
  macrosChanged = $derived(!same(this.macros, this.#savedMacros))
  rgbChanged = $derived(!same(this.rgb, this.#savedRgb))
  canUndo = $derived(this.#undo.length > 0)
  canRedo = $derived(this.#redo.length > 0)

  say(text: string, bad = false) {
    this.notice = { text, bad }
    clearTimeout(this.#noticeTimer)
    this.#noticeTimer = window.setTimeout(() => (this.notice = null), bad ? 9000 : 3500)
  }

  async attempt<T>(work: () => Promise<T>): Promise<T | undefined> {
    this.busy = true
    try {
      return await work()
    } catch (e) {
      this.say(String(e), true)
    } finally {
      this.busy = false
    }
  }

  async load() {
    try {
      const s = await api.snapshot()
      this.#layers = s.layers
      this.rgb = s.rgb
      this.#savedRgb = { ...s.rgb }
      if (!this.macrosChanged) this.macros = structuredClone(s.macros)
      this.#savedMacros = s.macros
      for (const [k, code] of this.#edits) if (this.#onKeyboard(k) === code) this.#edits.delete(k)
      this.link = 'online'
    } catch {
      this.link = 'offline'
    }
  }

  /** Follows the cable: called on a timer while the window is open. */
  async watch() {
    if (this.busy) return
    const alive = await api.ping()
    if (!alive) this.link = 'offline'
    else if (this.link !== 'online') await this.load()
  }

  code(row: number, col: number, layer = this.layer) {
    return this.#edits.get(keyOf(layer, row, col)) ?? this.#layers[layer]?.[row]?.[col] ?? 0
  }

  /** What the key does on this layer, looking through transparent keys to the layers below. */
  effective(row: number, col: number, layer = this.layer) {
    let l = layer
    while (l > 0 && this.code(row, col, l) === 1) l--
    return { code: this.code(row, col, l), inherited: l !== layer }
  }

  edited = (row: number, col: number, layer = this.layer) => this.#edits.has(keyOf(layer, row, col))
  layerEdited = (layer: number) => [...this.#edits.keys()].some((k) => k.startsWith(`${layer},`))
  original = (row: number, col: number, layer = this.layer) => this.#onKeyboard(keyOf(layer, row, col)) ?? 0

  assign(spot: Spot, code: number) {
    this.#commit([{ key: keyOf(this.layer, spot.row, spot.col), code }])
  }

  /** Puts a saved keyboard's keys and macros in as edits, so nothing is written until the person says so. */
  stage(s: Snapshot) {
    const places = [...KEYS, ...COVERED]
    const keys = s.layers.flatMap((layer, l) => places.map((p) => ({ key: keyOf(l, p.row, p.col), code: layer[p.row]![p.col]! })))
    this.#commit(keys.filter((k) => k.code !== BOOT))
    this.macros = structuredClone(s.macros)
  }

  undo() {
    const step = this.#undo.at(-1)
    if (!step) return
    this.#undo = this.#undo.slice(0, -1)
    this.#redo = [...this.#redo, step]
    for (const e of step) this.#put(e.key, e.before)
    this.#save()
  }

  redo() {
    const step = this.#redo.at(-1)
    if (!step) return
    this.#redo = this.#redo.slice(0, -1)
    this.#undo = [...this.#undo, step]
    for (const e of step) this.#put(e.key, e.after)
    this.#save()
  }

  discard() {
    this.#commit([...this.#edits.keys()].map((key) => ({ key, code: this.#onKeyboard(key) ?? 0 })))
    this.macros = structuredClone(this.#savedMacros)
  }

  async write() {
    const changes: KeyChange[] = [...this.#edits].map(([k, code]) => {
      const [layer, row, col] = k.split(',').map(Number) as [number, number, number]
      return { layer, row, col, code }
    })
    const done = await this.attempt(async () => {
      if (changes.length) {
        this.#layers = await api.writeKeys(changes)
        this.#edits.clear()
        this.#undo = []
        this.#redo = []
        this.#save()
      }
      if (this.macrosChanged) {
        this.#savedMacros = await api.writeMacros($state.snapshot(this.macros))
        this.macros = structuredClone(this.#savedMacros)
      }
      return true
    })
    if (done) this.say('キーボードに書き込みました')
  }

  /** Shows on the keyboard at once, at most 25 times a second. */
  setRgb(next: Partial<Rgb>) {
    if (!this.rgb) return
    Object.assign(this.rgb, next)
    clearTimeout(this.#rgbTimer)
    this.#rgbTimer = window.setTimeout(() => this.#sendRgb(), 40)
  }

  revertRgb() {
    if (this.#savedRgb) this.setRgb(this.#savedRgb)
  }

  async saveRgb() {
    const kept = $state.snapshot(this.rgb)
    const done = await this.attempt(async () => {
      await api.saveRgb()
      return true
    })
    if (!done) return
    this.#savedRgb = kept
    this.say('ライトの設定をキーボードに保存しました')
  }

  async #sendRgb() {
    if (this.#rgbSending || !this.rgb) return
    this.#rgbSending = true
    const sent = $state.snapshot(this.rgb)
    let ok = true
    try {
      await api.writeRgb(sent)
    } catch (e) {
      ok = false
      this.say(String(e), true)
    }
    this.#rgbSending = false
    if (ok && !same(sent, this.rgb)) void this.#sendRgb()
  }

  #onKeyboard(key: string) {
    const [l, r, c] = key.split(',').map(Number) as [number, number, number]
    return this.#layers[l]?.[r]?.[c]
  }

  #commit(list: { key: string; code: number }[]) {
    const step: Edit = []
    for (const { key, code } of list) {
      const before = this.#edits.get(key)
      const after = code === this.#onKeyboard(key) ? undefined : code
      if (before === after) continue
      step.push({ key, before, after })
      this.#put(key, after)
    }
    if (!step.length) return
    this.#undo = [...this.#undo, step]
    this.#redo = []
    this.#save()
  }

  #put(key: string, code: number | undefined) {
    if (code === undefined) this.#edits.delete(key)
    else this.#edits.set(key, code)
  }

  #save() {
    localStorage.setItem(DRAFT, JSON.stringify([...this.#edits]))
  }
}

export const kb = new Keyboard()
