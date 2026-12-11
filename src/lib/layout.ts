/** The ANSI arrangement this keyboard reports (layout options 0), in key units from the top-left key. */
export type Key = { row: number; col: number; x: number; y: number; w: number; mod: boolean }
type Part = { at: [row: number, col: number]; w?: number; gap?: number }

const MODS = new Set(
  '0,0 0,5 0,6 0,7 0,8 0,13 1,14 2,0 2,14 3,0 3,12 3,13 3,14 4,0 4,12 4,13 5,0 5,1 5,2 5,10 5,11 5,12 5,13 5,14'.split(' '),
)

const run = (y: number, parts: Part[]): Key[] => {
  let x = 0
  return parts.map(({ at: [row, col], w = 1, gap = 0 }) => {
    x += gap
    const key = { row, col, x, y, w, mod: MODS.has(`${row},${col}`) }
    x += w
    return key
  })
}
const cells = (row: number, from: number, to: number, gap = 0): Part[] =>
  Array.from({ length: to - from + 1 }, (_, i) => ({ at: [row, from + i], gap: i ? 0 : gap }))

export const WIDTH = 16
export const HEIGHT = 6.25
export const SCREEN = { x: 15, y: 0 }

export const KEYS: Key[] = [
  ...run(0, [...cells(0, 0, 0), ...cells(0, 1, 4, 0.25), ...cells(0, 5, 8, 0.25), ...cells(0, 9, 12, 0.25), ...cells(0, 13, 13, 0.25)]),
  ...run(1.25, [...cells(1, 0, 12), { at: [3, 13], w: 2 }, { at: [1, 14] }]),
  ...run(2.25, [{ at: [2, 0], w: 1.5 }, ...cells(2, 1, 12), { at: [2, 13], w: 1.5 }, { at: [2, 14] }]),
  ...run(3.25, [{ at: [3, 0], w: 1.75 }, ...cells(3, 1, 11), { at: [3, 12], w: 2.25 }, { at: [3, 14] }]),
  ...run(4.25, [{ at: [4, 0], w: 2.25 }, ...cells(4, 2, 11), { at: [4, 12], w: 1.75 }, { at: [4, 13] }]),
  ...run(5.25, [
    ...[0, 1, 2].map((c): Part => ({ at: [5, c], w: 1.25 })),
    { at: [5, 3], w: 6.25 },
    ...[10, 11].map((c): Part => ({ at: [5, c], w: 1.25 })),
    { at: [5, 12], gap: 0.5 },
    ...cells(5, 13, 14),
  ]),
]

/** The stock firmware wires the optional volume knob as three keys. */
export const KNOB = [
  { row: 0, col: 15, name: '左に回す' },
  { row: 1, col: 15, name: '右に回す' },
  { row: 4, col: 14, name: '押す' },
]
