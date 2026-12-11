import { api } from './api'

/** Every value a designer can turn. Colors are OKLCH triples, lengths are px unless named otherwise. */
export type Color = [l: number, c: number, h: number]
export type Tokens = {
  desk: Color; case: Color; alpha: Color; alphaInk: Color; mod: Color; modInk: Color; accent: Color; accentInk: Color
  gap: number; radius: number; skirt: number; dish: number; shadow: number; light: number; bezel: number
  legendFont: string; legendSize: number; legendWeight: number; legendPlace: 'corner' | 'center'
  uiFont: string; uiSize: number; uiRadius: number; density: number; contrast: number
  stiffness: number; damping: number; mass: number; travel: number; stagger: number
  css: string
}
export type ColorName = { [K in keyof Tokens]: Tokens[K] extends Color ? K : never }[keyof Tokens]
export type NumberName = { [K in keyof Tokens]: Tokens[K] extends number ? K : never }[keyof Tokens]
export type Colorway = { name: string; tokens: Tokens }

const GROTESK = 'Hanken Grotesk Variable'
const MONO = 'Martian Mono Variable'

type Shape = Omit<Tokens, ColorName>
const shape: Shape = {
  gap: 3, radius: 7, skirt: 7, dish: 0.35, shadow: 0.45, light: 170, bezel: 18,
  legendFont: GROTESK, legendSize: 15, legendWeight: 560, legendPlace: 'corner',
  uiFont: GROTESK, uiSize: 13.5, uiRadius: 8, density: 1, contrast: 0.74,
  stiffness: 520, damping: 26, mass: 1, travel: 4, stagger: 6,
  css: '',
}

/** Colorways, the way keycap sets are sold. The app is painted from the same eight colors as the keys. */
export const COLORWAYS: Colorway[] = [
  {
    name: 'Persimmon',
    tokens: {
      ...shape, desk: [0.885, 0.012, 215], case: [0.36, 0.028, 235], alpha: [0.955, 0.012, 85], alphaInk: [0.33, 0.03, 235],
      mod: [0.52, 0.045, 225], modInk: [0.97, 0.01, 85], accent: [0.66, 0.19, 38], accentInk: [0.2, 0.04, 40],
    },
  },
  {
    name: 'Night Ferry',
    tokens: {
      ...shape, desk: [0.21, 0.03, 250], case: [0.14, 0.02, 250], alpha: [0.33, 0.04, 248], alphaInk: [0.9, 0.04, 200],
      mod: [0.26, 0.04, 250], modInk: [0.78, 0.07, 205], accent: [0.84, 0.16, 95], accentInk: [0.24, 0.05, 80],
    },
  },
  {
    name: 'Matcha',
    tokens: {
      ...shape, desk: [0.83, 0.045, 125], case: [0.93, 0.02, 110], alpha: [0.95, 0.025, 115], alphaInk: [0.36, 0.07, 140],
      mod: [0.5, 0.085, 140], modInk: [0.96, 0.03, 115], accent: [0.36, 0.075, 145], accentInk: [0.94, 0.06, 115],
    },
  },
  {
    name: 'Sakura Milk',
    tokens: {
      ...shape, radius: 11, dish: 0.22, shadow: 0.25, desk: [0.92, 0.028, 5], case: [0.975, 0.008, 10], alpha: [0.985, 0.006, 40], alphaInk: [0.46, 0.08, 5],
      mod: [0.84, 0.075, 5], modInk: [0.38, 0.1, 5], accent: [0.56, 0.17, 8], accentInk: [0.985, 0.01, 10],
    },
  },
  {
    name: 'Phosphor',
    tokens: {
      ...shape, radius: 3, dish: 0.15, skirt: 5, legendFont: MONO, legendSize: 11.5, legendWeight: 500, legendPlace: 'center', uiFont: MONO, uiSize: 12, uiRadius: 2,
      desk: [0.16, 0.015, 150], case: [0.1, 0.01, 150], alpha: [0.21, 0.02, 150], alphaInk: [0.86, 0.19, 148], mod: [0.16, 0.02, 150], modInk: [0.68, 0.15, 148], accent: [0.86, 0.2, 148], accentInk: [0.16, 0.03, 150],
    },
  },
  {
    name: 'Showa',
    tokens: {
      ...shape, radius: 5, skirt: 9, dish: 0.6, desk: [0.72, 0.03, 80], case: [0.82, 0.025, 85], alpha: [0.87, 0.022, 85], alphaInk: [0.28, 0.02, 60],
      mod: [0.66, 0.02, 75], modInk: [0.24, 0.02, 60], accent: [0.47, 0.13, 255], accentInk: [0.96, 0.015, 85],
    },
  },
]

export const oklch = ([l, c, h]: Color, a?: number) => `oklch(${l} ${c} ${h}${a === undefined ? '' : ` / ${a}`})`

/** A damped spring from 0 to 1, as a CSS easing and the time it takes to settle. */
export function spring({ stiffness, damping, mass }: Pick<Tokens, 'stiffness' | 'damping' | 'mass'>) {
  const w = Math.sqrt(stiffness / mass)
  const z = damping / (2 * Math.sqrt(stiffness * mass))
  const at = (t: number) => {
    if (z >= 1) return 1 - Math.exp(-w * t) * (1 + w * t)
    const d = w * Math.sqrt(1 - z * z)
    return 1 - Math.exp(-z * w * t) * (Math.cos(d * t) + ((z * w) / d) * Math.sin(d * t))
  }
  const seconds = Math.min(2, 5.5 / (Math.min(z, 1) * w))
  const points = Array.from({ length: 41 }, (_, i) => (i === 40 ? 1 : at((seconds * i) / 40)))
  return { ms: Math.round(seconds * 1000), points, easing: `linear(${points.map((p) => +p.toFixed(4)).join(',')})` }
}

function luminance([L, C, H]: Color) {
  const a = C * Math.cos((H * Math.PI) / 180)
  const b = C * Math.sin((H * Math.PI) / 180)
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3
  const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3
  const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3
  const clip = (v: number) => Math.min(1, Math.max(0, v))
  return (
    0.2126 * clip(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s) +
    0.7152 * clip(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s) +
    0.0722 * clip(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s)
  )
}

/** WCAG contrast ratio. */
export function contrast(a: Color, b: Color) {
  const [x, y] = [luminance(a), luminance(b)]
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05)
}

function variables(t: Tokens): Record<string, string> {
  const s = spring(t)
  const [L, C, H] = t.desk
  const dark = L < 0.6
  const ink: Color = dark ? [0.96, C * 0.4, H] : [0.22, Math.min(0.03, C * 1.6), H]
  return {
    '--desk': oklch(t.desk), '--case': oklch(t.case), '--alpha': oklch(t.alpha), '--alpha-ink': oklch(t.alphaInk),
    '--mod': oklch(t.mod), '--mod-ink': oklch(t.modInk), '--accent': oklch(t.accent), '--accent-ink': oklch(t.accentInk),
    '--ink': oklch(ink), '--muted': oklch(ink, t.contrast), '--line': oklch(ink, 0.16),
    '--panel': oklch([Math.min(1, L + (dark ? 0.045 : 0.05)), C * 0.8, H]), '--field': oklch([Math.max(0, L + (dark ? -0.04 : -0.035)), C, H]),
    '--scheme': dark ? 'dark' : 'light',
    '--gap': `${t.gap}px`, '--key-radius': `${t.radius}px`, '--skirt': `${t.skirt}px`, '--dish': `${t.dish}`, '--shadow': `${t.shadow}`,
    '--light': `${t.light}deg`, '--bezel': `${t.bezel}px`,
    '--legend-font': `"${t.legendFont}"`, '--legend-size': `${t.legendSize}`, '--legend-weight': `${t.legendWeight}`,
    '--ui-font': `"${t.uiFont}"`, '--ui-size': `${t.uiSize}px`, '--ui-radius': `${t.uiRadius}px`, '--d': `${t.density}`,
    '--travel': `${t.travel}px`, '--stagger': `${t.stagger}ms`, '--spring': s.easing, '--spring-ms': `${s.ms}ms`,
  }
}

export const cssText = (t: Tokens) =>
  `:root {\n${Object.entries(variables(t)).map(([k, v]) => `  ${k}: ${v};`).join('\n')}\n}\n${t.css}`

function isTokens(v: unknown): v is Partial<Tokens> {
  if (!v || typeof v !== 'object') return false
  return Object.entries(v).every(([k, x]) => {
    const ref = COLORWAYS[0]!.tokens[k as keyof Tokens]
    if (Array.isArray(ref)) return Array.isArray(x) && x.length === 3 && x.every(Number.isFinite)
    return ref !== undefined && typeof x === typeof ref
  })
}

class Theme {
  t = $state<Tokens>(structuredClone(COLORWAYS[0]!.tokens))
  name = $state(COLORWAYS[0]!.name)
  mine = $state.raw<Colorway[]>([])
  comparing = $state(false)
  #saveTimer = 0
  #past: string[] = []
  #future: string[] = []

  base = $derived([...COLORWAYS, ...this.mine].find((c) => c.name === this.name)?.tokens ?? COLORWAYS[0]!.tokens)
  changed = $derived(JSON.stringify(this.t) !== JSON.stringify(this.base))
  shown = $derived(this.comparing ? this.base : this.t)

  async load() {
    const p = (await api.uiPrefs().catch(() => null)) as { tokens?: unknown; name?: string; mine?: Colorway[] } | null
    if (isTokens(p?.tokens)) Object.assign(this.t, p.tokens)
    if (p?.name) this.name = p.name
    if (Array.isArray(p?.mine)) this.mine = p.mine.filter((m) => isTokens(m.tokens)).map((m) => ({ name: m.name, tokens: { ...COLORWAYS[0]!.tokens, ...m.tokens } }))
  }

  /** Call before a change so it can be undone. */
  mark() {
    const now = JSON.stringify(this.t)
    if (this.#past.at(-1) !== now) this.#past.push(now)
    this.#future = []
  }

  step(dir: -1 | 1) {
    const [from, to] = dir < 0 ? [this.#past, this.#future] : [this.#future, this.#past]
    const now = JSON.stringify(this.t)
    let next = from.pop()
    if (next === now) next = from.pop()
    if (!next) return
    to.push(now)
    this.t = JSON.parse(next)
    this.save()
  }

  use(c: Colorway) {
    this.mark()
    this.t = structuredClone(c.tokens)
    this.name = c.name
    this.save()
  }

  /** Returns whether the text was a usable theme. */
  paste(text: string) {
    let v: unknown
    try {
      v = JSON.parse(text)
    } catch {
      return false
    }
    if (!isTokens(v) || !Object.keys(v).length) return false
    this.mark()
    Object.assign(this.t, v)
    this.save()
    return true
  }

  keep(name: string) {
    this.mine = [...this.mine.filter((m) => m.name !== name), { name, tokens: $state.snapshot(this.t) as Tokens }]
    this.name = name
    this.save()
  }

  drop(name: string) {
    this.mine = this.mine.filter((m) => m.name !== name)
    this.name = COLORWAYS[0]!.name
    this.save()
  }

  save() {
    clearTimeout(this.#saveTimer)
    this.#saveTimer = window.setTimeout(() => void api.setUiPrefs({ tokens: $state.snapshot(this.t), name: this.name, mine: this.mine }), 300)
  }
}

export const theme = new Theme()
