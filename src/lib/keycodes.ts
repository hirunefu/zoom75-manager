/** QMK keycodes of VIA protocol 11. `cap` is what a keycap shows, `name` what tooltips use. Search looks in both and in `find`. */
export type Code = { code: number; cap: string; name: string; dom?: string; find?: string }
export type Group = { id: string; title: string; codes: Code[]; note?: string }

const c = (code: number, cap: string, name = cap, dom?: string, find?: string): Code => ({ code, cap, name, dom, find })

const letters = [...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'].map((l, i) => c(4 + i, l, l, `Key${l}`))
const digits = [...'1234567890'].map((d, i) => c(0x1e + i, d, d, `Digit${d}`))
const fkeys = Array.from({ length: 12 }, (_, i) => c(0x3a + i, `F${i + 1}`, `F${i + 1}`, `F${i + 1}`))
const fkeys2 = Array.from({ length: 12 }, (_, i) => c(0x68 + i, `F${i + 13}`, `F${i + 13}`, `F${i + 13}`))

const symbols = [
  c(0x35, '`', 'バッククォート ~', 'Backquote'), c(0x2d, '-', 'ハイフン _', 'Minus'), c(0x2e, '=', 'イコール +', 'Equal'),
  c(0x2f, '[', '角かっこ {', 'BracketLeft'), c(0x30, ']', '角かっこ閉じ }', 'BracketRight'), c(0x31, '\\', 'バックスラッシュ |', 'Backslash'),
  c(0x33, ';', 'セミコロン :', 'Semicolon'), c(0x34, "'", 'クォート "', 'Quote'), c(0x36, ',', 'カンマ <', 'Comma'),
  c(0x37, '.', 'ピリオド >', 'Period'), c(0x38, '/', 'スラッシュ ?', 'Slash'),
]
const editing = [
  c(0x29, 'Esc', 'エスケープ', 'Escape'), c(0x2b, 'Tab', 'タブ', 'Tab'), c(0x2c, 'Space', 'スペース', 'Space'), c(0x28, 'Enter', 'エンター', 'Enter'),
  c(0x2a, 'Back', 'バックスペース Backspace', 'Backspace'), c(0x4c, 'Del', 'デリート Delete', 'Delete'), c(0x49, 'Ins', 'インサート Insert', 'Insert'),
  c(0x39, 'Caps', 'キャプスロック Caps Lock', 'CapsLock'), c(0x65, 'Menu', 'メニュー', 'ContextMenu'),
]
const modifiers = [
  c(0xe0, 'Ctrl', '左Ctrl', 'ControlLeft'), c(0xe1, 'Shift', '左Shift', 'ShiftLeft'), c(0xe2, 'Alt', '左Alt', 'AltLeft'), c(0xe3, 'Win', '左Win', 'MetaLeft'),
  c(0xe4, 'R Ctrl', '右Ctrl', 'ControlRight'), c(0xe5, 'R Shift', '右Shift', 'ShiftRight'), c(0xe6, 'R Alt', '右Alt', 'AltRight'), c(0xe7, 'R Win', '右Win', 'MetaRight'),
]
const navigation = [
  c(0x52, '↑', '上矢印 up', 'ArrowUp'), c(0x51, '↓', '下矢印 down', 'ArrowDown'), c(0x50, '←', '左矢印 left', 'ArrowLeft'), c(0x4f, '→', '右矢印 right', 'ArrowRight'),
  c(0x4a, 'Home', 'ホーム', 'Home'), c(0x4d, 'End', 'エンド', 'End'), c(0x4b, 'PgUp', 'ページアップ Page Up', 'PageUp'), c(0x4e, 'PgDn', 'ページダウン Page Down', 'PageDown'),
]
const system = [
  c(0x46, 'PrtSc', 'スクリーンショット Print Screen', 'PrintScreen'), c(0x47, 'ScrLk', 'スクロールロック', 'ScrollLock'), c(0x48, 'Pause', 'ポーズ', 'Pause'),
  c(0xa5, 'Power', '電源'), c(0xa6, 'Sleep', 'スリープ'), c(0xa7, 'Wake', '復帰'),
]
/** Alt+`, which switches the Japanese input method on both US and Japanese layouts. */
export const IME_TOGGLE = 0x0435
/** Windows takes the first three on any layout. The rest only reach programs when it treats the keyboard as Japanese. */
const japanese = [
  c(0x90, 'IME入', '日本語入力オン', 'Lang1', 'かな lang1 ime on'), c(0x91, 'IME切', '日本語入力オフ', 'Lang2', '英数 lang2 ime off'), c(IME_TOGGLE, '半/全', '日本語入力の切り替え', undefined, '半角/全角 alt+` ime'),
  c(0x8a, '変換', '変換', 'Convert'), c(0x8b, '無変換', '無変換', 'NonConvert'), c(0x88, 'かな', 'カタカナひらがな', 'KanaMode'), c(0x87, 'ろ', 'ろ', 'IntlRo'), c(0x89, '¥', '円記号', 'IntlYen'),
]
const media = [
  c(0xa8, 'Mute', '消音 ミュート'), c(0xaa, 'Vol −', '音量を下げる'), c(0xa9, 'Vol +', '音量を上げる'), c(0xae, 'Play', '再生 一時停止'),
  c(0xac, 'Prev', '前の曲'), c(0xab, 'Next', '次の曲'), c(0xad, 'Stop', '停止'), c(0xbc, 'Rew', '巻き戻し'), c(0xbb, 'FFwd', '早送り'),
  c(0xbd, 'Bri +', '画面を明るく'), c(0xbe, 'Bri −', '画面を暗く'),
]
const apps = [
  c(0xb1, 'Mail', 'メール'), c(0xb2, 'Calc', '電卓'), c(0xb3, 'PC', 'エクスプローラー マイコンピューター'), c(0xb4, 'Find', 'ブラウザー検索'),
  c(0xb5, 'Web', 'ブラウザーホーム'), c(0xb6, 'Back ←', 'ブラウザー 戻る'), c(0xb7, 'Fwd →', 'ブラウザー 進む'), c(0xb9, 'Reload', 'ブラウザー 更新'), c(0xba, 'Fav', 'お気に入り'),
]
const numpad = [
  c(0x53, 'NumLk', 'ナムロック', 'NumLock'), c(0x54, 'Num /', 'テンキー /', 'NumpadDivide'), c(0x55, 'Num *', 'テンキー *', 'NumpadMultiply'),
  c(0x56, 'Num −', 'テンキー -', 'NumpadSubtract'), c(0x57, 'Num +', 'テンキー +', 'NumpadAdd'), c(0x58, 'Num ↵', 'テンキー Enter', 'NumpadEnter'),
  ...[...'1234567890'].map((d, i) => c(0x59 + i, `Num ${d}`, `テンキー ${d}`, `Numpad${d}`)), c(0x63, 'Num .', 'テンキー .', 'NumpadDecimal'),
]
const mouse = [
  c(0xcd, 'Ms ↑', 'マウス 上'), c(0xce, 'Ms ↓', 'マウス 下'), c(0xcf, 'Ms ←', 'マウス 左'), c(0xd0, 'Ms →', 'マウス 右'),
  c(0xd1, 'Click', '左クリック'), c(0xd2, 'R Click', '右クリック'), c(0xd3, 'M Click', '中クリック'), c(0xd4, 'Ms 4', 'マウス 戻る'), c(0xd5, 'Ms 5', 'マウス 進む'),
  c(0xd9, 'Wh ↑', 'ホイール 上'), c(0xda, 'Wh ↓', 'ホイール 下'), c(0xdb, 'Wh ←', 'ホイール 左'), c(0xdc, 'Wh →', 'ホイール 右'),
]
const lighting = [
  c(0x7820, 'RGB', 'ライト 入切'), c(0x7821, 'RGB ▸', '次のライト効果'), c(0x7822, 'RGB ◂', '前のライト効果'), c(0x7823, 'Hue +', '色相 +'), c(0x7824, 'Hue −', '色相 −'),
  c(0x7825, 'Sat +', '彩度 +'), c(0x7826, 'Sat −', '彩度 −'), c(0x7827, 'Lum +', 'ライト 明るく'), c(0x7828, 'Lum −', 'ライト 暗く'), c(0x7829, 'Spd +', 'ライト 速く'), c(0x782a, 'Spd −', 'ライト 遅く'),
]
const device = [
  c(0x7f0e, 'LCD', 'ディスプレイ 入切'), c(0x7f0f, 'LCD ▸', '次の画面'), c(0x7f10, 'LCD ◂', '前の画面'),
  c(0x7f08, 'USB', 'USB接続に切り替え'), c(0x7f0d, '2.4G', '2.4GHz接続に切り替え'), c(0x7f09, 'BT 1', 'Bluetooth 1'), c(0x7f0a, 'BT 2', 'Bluetooth 2'), c(0x7f0b, 'BT 3', 'Bluetooth 3'),
  c(0x7f04, 'WinMd', 'Windowsモード'), c(0x7f05, 'MacMd', 'Macモード'), c(0x7f0c, 'GUI', 'GUIの切り替え'), c(0x7f07, 'Zzz', 'キーボードをスリープ'), c(0x7f06, 'Lamp', 'ライトのテスト'),
  c(0x7f02, 'Tasks', 'タスクビュー'), c(0x7f03, 'Files', 'エクスプローラー'), c(0x7f00, 'MCtl', 'Mission Control'), c(0x7f01, 'LPad', 'Launchpad'),
]
const perLayer = (base: number, cap: string, name: string) => Array.from({ length: 6 }, (_, n) => c(base + n, `${cap} ${n}`, `レイヤー${n} ${name}`))
const macros = Array.from({ length: 16 }, (_, n) => c(0x7700 + n, `M${n + 1}`, `マクロ ${n + 1}`))

const TRANSPARENT = c(1, '▽', '下のレイヤーと同じ')
const NOTHING = c(0, '', '何もしない')
/** Pressing it stops the keyboard until its firmware is loaded again, so the app shows it but never offers it. */
export const BOOT = 0x7c00

export const GROUPS: Group[] = [
  { id: 'basic', title: '文字', codes: [...letters, ...digits, ...symbols] },
  { id: 'edit', title: '編集と移動', codes: [...editing, ...navigation, ...modifiers, ...system] },
  {
    id: 'ja',
    title: '日本語',
    codes: japanese,
    note: 'IME入、IME切、半/全は、英語配列のWindowsでも使えます。ほかのキーは、Windowsのキーボードの種類が日本語（106/109キー）のときだけ働きます。',
  },
  { id: 'f', title: 'Fキー', codes: [...fkeys, ...fkeys2] },
  { id: 'media', title: 'メディア', codes: [...media, ...apps] },
  {
    id: 'layer',
    title: 'レイヤー',
    codes: [...perLayer(0x5220, 'MO', '押している間'), ...perLayer(0x5260, 'TG', '入切'), ...perLayer(0x5280, 'OSL', '次の1打だけ'), ...perLayer(0x5200, 'TO', 'へ移動')],
  },
  { id: 'macro', title: 'マクロ', codes: macros },
  { id: 'device', title: '本体とライト', codes: [...device, ...lighting] },
  { id: 'mouse', title: 'マウス', codes: mouse },
  { id: 'num', title: 'テンキー', codes: numpad },
]

const offered = [...GROUPS.flatMap((g) => g.codes), TRANSPARENT, NOTHING]
const byCode = new Map([...offered, c(BOOT, 'Boot', 'ファームウェア書き込みモード')].map((k) => [k.code, k]))
const byDom = new Map(offered.filter((k) => k.dom).map((k) => [k.dom!, k.code]))

export const codeForDom = (dom: string) => byDom.get(dom)
export const isBasic = (code: number) => code > 3 && code < 0xe8

export const MOD_BITS = [
  { bit: 1, name: 'Ctrl' },
  { bit: 2, name: 'Shift' },
  { bit: 4, name: 'Alt' },
  { bit: 8, name: 'Win' },
]
const modNames = (mask: number) => MOD_BITS.filter((m) => mask & m.bit).map((m) => (mask & 16 ? `R ${m.name}` : m.name)).join('+')

export const combo = (mods: number, key: number) => (mods << 8) | key
export const modTap = (mods: number, key: number) => 0x2000 | (mods << 8) | key
export const layerTap = (layer: number, key: number) => 0x4000 | (layer << 8) | key
/** The plain key inside a combined keycode. */
export const inner = (code: number) => (code < 0x5000 ? code & 0xff : 0)

export function describe(code: number): { cap: string; sub?: string; name: string } {
  const known = byCode.get(code)
  if (known) return known
  const base = byCode.get(code & 0xff)?.cap ?? ''
  const mask = (code >> 8) & 31
  if (code > 0xff && code < 0x2000) return { cap: base, sub: modNames(mask), name: `${modNames(mask)}+${base}` }
  if (code >= 0x2000 && code < 0x4000) return { cap: base, sub: modNames(mask), name: `短く押すと${base}、長押しで${modNames(mask)}` }
  if (code >= 0x4000 && code < 0x5000) return { cap: base, sub: `L${mask & 15}`, name: `短く押すと${base}、長押しでレイヤー${mask & 15}` }
  const hex = `0x${code.toString(16).toUpperCase().padStart(4, '0')}`
  return { cap: hex, name: `アプリが知らないキーコード ${hex}` }
}

export function search(query: string): Code[] {
  const q = query.trim().toLowerCase()
  const rank = (k: Code) => {
    const cap = k.cap.toLowerCase()
    if (cap === q) return 0
    if (cap.startsWith(q)) return 1
    return `${cap} ${k.name.toLowerCase()} ${k.find ?? ''}`.includes(q) ? 2 : 3
  }
  return offered.filter((k) => rank(k) < 3).sort((a, b) => rank(a) - rank(b))
}
