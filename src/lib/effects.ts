import type { Rgb } from './api'
import { HEIGHT, KEYS, WIDTH } from './layout'

/** In the order of QMK's RGB Matrix, which this keyboard's VIA definition points to. */
export const EFFECTS = [
  '消灯', '単色', '修飾キーを色分け', '縦グラデーション', '横グラデーション', '呼吸', '彩度の帯', '明るさの帯', '彩度の風車', '明るさの風車', '彩度のらせん', '明るさのらせん',
  '全体の色めぐり', '左右の虹', '上下の虹', '中心から広がる虹', '2点から広がる虹', '虹のくさび', '回る虹', '虹のらせん', '2つの灯台', '虹の灯台', '虹の風車', '雨粒', 'カラフルな雨粒',
  '色相の呼吸', '色相の振り子', '色相の波', '打鍵ヒートマップ', 'デジタルレイン', '押したキー（単純）', '押したキー', '広く反応', '広く反応（重ね）', '十字に反応', '十字に反応（重ね）',
  '放射に反応', '放射に反応（重ね）', '虹の波紋', '虹の波紋（重ね）', '単色の波紋', '単色の波紋（重ね）',
]
export const REACTIVE = (effect: number) => effect === 28 || effect >= 30

export type Hit = { x: number; y: number; at: number }

const mid = { x: WIDTH / 2, y: HEIGHT / 2 }
const wrap = (n: number) => ((n % 1) + 1) % 1
const noise = (n: number) => wrap(Math.sin(n) * 43758.5453)

/** Hue, saturation and value (0..1) of one key. An approximation, for preview only. */
function shade(effect: number, x: number, y: number, t: number, hue: number, sat: number, mod: boolean, hits: Hit[]): [number, number, number] {
  const nx = x / WIDTH
  const ny = y / HEIGHT
  const angle = Math.atan2(y - mid.y, x - mid.x) / (2 * Math.PI)
  const dist = Math.hypot(x - mid.x, y - mid.y) / mid.x
  const pulse = 0.5 - 0.5 * Math.cos(t * 2)
  switch (effect) {
    case 0: return [0, 0, 0]
    case 1: return [hue, sat, 1]
    case 2: return [mod ? hue + 0.25 : hue, sat, 1]
    case 3: return [hue + ny * 0.5, sat, 1]
    case 4: return [hue + nx * 0.5, sat, 1]
    case 5: return [hue, sat, pulse]
    case 6: return [hue, sat * wrap(nx - t * 0.4), 1]
    case 7: return [hue, sat, wrap(nx - t * 0.4)]
    case 8: return [hue, sat * wrap(angle * 3 - t * 0.4), 1]
    case 9: return [hue, sat, wrap(angle * 3 - t * 0.4)]
    case 10: return [hue, sat * wrap(angle + dist - t * 0.4), 1]
    case 11: return [hue, sat, wrap(angle + dist - t * 0.4)]
    case 12: return [t * 0.2, sat, 1]
    case 13: return [nx - t * 0.25, sat, 1]
    case 14: return [ny - t * 0.25, sat, 1]
    case 15: case 16: return [dist - t * 0.25, sat, 1]
    case 17: return [nx + Math.abs(ny - 0.5) - t * 0.3, sat, 1]
    case 18: case 21: case 22: return [angle + t * 0.2, sat, 1]
    case 19: return [angle + dist - t * 0.25, sat, 1]
    case 20: return [hue + (Math.cos((angle + t * 0.15) * 2 * Math.PI) > 0 ? 0.25 : 0), sat, 1]
    case 23: case 24: {
      const drop = noise(x * 12.9 + y * 78.2 + Math.floor(t * 1.2 + noise(x * 7.3 + y * 3.1)) * 37.7)
      if (drop > 0.8) return [effect === 24 ? wrap(drop * 31) : hue + 0.5, sat, 1]
      return [hue, sat, effect === 24 ? 0.12 : 1]
    }
    case 25: return [hue + pulse * 0.08, sat, 1]
    case 26: return [hue + Math.sin(t) * nx * 0.1, sat, 1]
    case 27: return [hue + Math.sin(nx * 6 - t * 2) * 0.05, sat, 1]
    case 29: return [0.36, 1, Math.max(0, 1 - wrap(t * 0.7 + noise(Math.floor(x) * 9.17) - ny * 0.8) * 1.8)]
  }
  let v = 0
  for (const h of hits) {
    const age = t - h.at
    const d = Math.hypot(x - h.x, y - h.y)
    const reach = (r: number) => Math.max(0, 1 - d / r)
    const shape =
      effect >= 38 ? Math.max(0, 1 - Math.abs(d - age * 9))
      : effect >= 36 ? reach(6)
      : effect >= 34 ? (Math.min(Math.abs(x - h.x), Math.abs(y - h.y)) < 0.6 ? 1 : 0)
      : effect >= 32 || effect === 28 ? reach(2.2)
      : reach(0.8)
    v = Math.max(v, Math.max(0, 1 - age * 1.4) * shape)
  }
  if (effect === 28) return [0.66 * (1 - v), 1, v]
  return [effect === 38 || effect === 39 ? hue + v * 0.5 : hue, sat, v]
}

export function paint(g: CanvasRenderingContext2D, unit: number, rgb: Rgb, seconds: number, hits: Hit[]) {
  g.clearRect(0, 0, g.canvas.width, g.canvas.height)
  const t = seconds * (0.2 + rgb.speed / 127)
  const aged = hits.map((h) => ({ ...h, at: t - (seconds - h.at) }))
  for (const k of KEYS) {
    const [h, s, v] = shade(rgb.effect, k.x + k.w / 2, k.y + 0.5, t, rgb.hue / 255, rgb.saturation / 255, k.mod, aged)
    const lit = v * (rgb.brightness / 255)
    if (lit < 0.01) continue
    g.fillStyle = `hsl(${wrap(h) * 360} 100% ${100 - s * 50}% / ${lit})`
    g.fillRect(k.x * unit, k.y * unit, k.w * unit, unit)
  }
}
