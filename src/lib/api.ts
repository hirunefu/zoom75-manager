import { invoke } from '@tauri-apps/api/core'

export type Layer = number[][]
export type Rgb = { brightness: number; effect: number; speed: number; hue: number; saturation: number }
export type Step =
  | { kind: 'text'; text: string }
  | { kind: 'tap' | 'down' | 'up'; code: number }
  | { kind: 'delay'; ms: number }
export type Macro = Step[]
export type Snapshot = { layers: Layer[]; rgb: Rgb; macros: Macro[] }
export type KeyChange = { layer: number; row: number; col: number; code: number }
export type Profile = { id: string; name: string; savedAt: string; backup: boolean }
export type Source = 'off' | 'cpuTemp' | 'cpuLoad' | 'memLoad' | 'gpuTemp' | 'gpuLoad'
export type FeedConfig = { enabled: boolean; clock: boolean; cpu: Source; gpu: Source; fan: boolean; net: boolean }
export type Readings = Record<'cpuTemp' | 'cpuLoad' | 'memLoad' | 'gpuTemp' | 'gpuLoad' | 'gpuFan' | 'net', number | null>

export const api = {
  ping: () => invoke<boolean>('ping'),
  snapshot: () => invoke<Snapshot>('snapshot'),
  writeKeys: (changes: KeyChange[]) => invoke<Layer[]>('write_keys', { changes }),
  writeRgb: (rgb: Rgb) => invoke<void>('write_rgb', { rgb }),
  saveRgb: () => invoke<void>('save_rgb'),
  writeMacros: (macros: Macro[]) => invoke<Macro[]>('write_macros', { macros }),
  profiles: () => invoke<Profile[]>('profiles'),
  profileSave: (name: string) => invoke<void>('profile_save', { name }),
  profileLoad: (p: Profile) => invoke<Snapshot>('profile_load', { id: p.id, backup: p.backup }),
  profileDelete: (p: Profile) => invoke<void>('profile_delete', { id: p.id, backup: p.backup }),
  openDataFolder: () => invoke<void>('open_data_folder'),
  feed: () => invoke<FeedConfig>('feed'),
  setFeed: (config: FeedConfig) => invoke<void>('set_feed', { config }),
  uiPrefs: () => invoke<unknown>('ui_prefs'),
  setUiPrefs: (prefs: unknown) => invoke<void>('set_ui_prefs', { prefs }),
  sendPicture: (pixels: Uint8Array, speed: number) => invoke<void>('send_picture', pixels, { headers: { speed: `${speed}` } }),
  restorePicture: () => invoke<void>('restore_picture'),
  autostart: () => invoke<boolean>('autostart'),
  setAutostart: (on: boolean) => invoke<void>('set_autostart', { on }),
}
