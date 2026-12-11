<script lang="ts">
  import { onMount } from 'svelte'
  import { api, type FeedConfig, type Source } from '../lib/api'
  import Picture from './Picture.svelte'
  import { kb } from '../lib/state.svelte'

  let { capture = $bindable(false) }: { capture?: boolean } = $props()

  let config = $state<FeedConfig | null>(null)
  let autostart = $state(false)
  let view = $state<'feed' | 'picture'>('feed')

  const SOURCES: { id: Source; name: string; unit: string }[] = [
    { id: 'off', name: '送らない', unit: '' },
    { id: 'cpuLoad', name: 'CPU使用率', unit: '%' },
    { id: 'cpuTemp', name: 'CPU温度', unit: '℃' },
    { id: 'gpuTemp', name: 'GPU温度', unit: '℃' },
    { id: 'gpuLoad', name: 'GPU使用率', unit: '%' },
    { id: 'memLoad', name: 'メモリ使用率', unit: '%' },
  ]

  onMount(async () => {
    config = await api.feed()
    autostart = await api.autostart()
  })

  async function change(next: Partial<FeedConfig>) {
    if (!config) return
    Object.assign(config, next)
    await kb.attempt(() => api.setFeed($state.snapshot(config!)))
  }

  async function setAutostart(on: boolean) {
    await kb.attempt(() => api.setAutostart(on))
    autostart = await api.autostart()
  }

  function reading(id: Source) {
    if (id === 'off') return ''
    const v = kb.readings?.[id]
    return v == null ? '取得できません' : `${v}${SOURCES.find((s) => s.id === id)!.unit}`
  }
  const net = $derived(kb.readings?.net == null ? '取得できません' : `${(kb.readings.net / 100).toFixed(1)} Mbps`)
  const fan = $derived(kb.readings?.gpuFan == null ? '取得できません' : `${kb.readings.gpuFan} rpm`)
</script>

<div class="tabs row" role="group" aria-label="映すもの">
  {#each [['feed', 'PCの情報'], ['picture', '画像とGIF']] as const as [id, title] (id)}
    <button class="btn" class:on={view === id} onclick={() => (view = id)}>{title}</button>
  {/each}
</div>
{#if view === 'picture'}
  <div class="pad"><Picture /></div>
{:else if config}
  <div class="screen">
    <div class="stack">
      <h2>PCの情報をディスプレイに映す</h2>
      <label class="switch big"><input type="checkbox" checked={config.enabled} onchange={(e) => change({ enabled: e.currentTarget.checked })} />{config.enabled ? '2秒ごとに送っています' : '止まっています'}</label>
      <p>ウィンドウを閉じても、タスクトレイに残って送り続けます。止めるにはこのスイッチを切るか、トレイのアイコンから終了します。</p>
      <label class="switch"><input type="checkbox" checked={autostart} onchange={(e) => setAutostart(e.currentTarget.checked)} />Windowsの起動時に始める</label>
    </div>
    <table>
      <thead><tr><th>ディスプレイの欄</th><th>送る値</th><th>いまの値</th></tr></thead>
      <tbody>
        {#each [['cpu', 'CPU温度の欄'], ['gpu', 'GPU温度の欄']] as const as [slot, title] (slot)}
          <tr>
            <td>{title}</td>
            <td>
              <select aria-label={title} value={config[slot]} onchange={(e) => change({ [slot]: e.currentTarget.value as Source })}>
                {#each SOURCES as s (s.id)}<option value={s.id}>{s.name}</option>{/each}
              </select>
            </td>
            <td class="num">{reading(config[slot])}</td>
          </tr>
        {/each}
        <tr>
          <td>ファンの欄</td>
          <td><label class="switch"><input type="checkbox" checked={config.fan} onchange={(e) => change({ fan: e.currentTarget.checked })} />GPUファンの回転数</label></td>
          <td class="num">{fan}</td>
        </tr>
        <tr>
          <td>通信速度の欄</td>
          <td><label class="switch"><input type="checkbox" checked={config.net} onchange={(e) => change({ net: e.currentTarget.checked })} />上りと下りの合計</label></td>
          <td class="num">{net}</td>
        </tr>
        <tr>
          <td>時計</td>
          <td><label class="switch"><input type="checkbox" checked={config.clock} onchange={(e) => change({ clock: e.currentTarget.checked })} />PCの時刻に合わせる</label></td>
          <td></td>
        </tr>
      </tbody>
    </table>
    {#if config.cpu === 'cpuTemp' && kb.readings && kb.readings.cpuTemp == null}
      <p class="hint">CPU温度を読むには、LibreHardwareMonitorを起動し、Options の Remote Web Server を有効にしてください。なければCPU使用率を選べます。</p>
    {/if}
  </div>
{/if}

<style>
  .tabs {
    padding: calc(12px * var(--d)) calc(26px * var(--d)) 0;
  }
  .pad {
    height: calc(100% - 46px * var(--d));
    display: grid;
    padding: 18px calc(30px * var(--d)) 18px;
  }
  .screen {
    height: calc(100% - 46px * var(--d));
    display: grid;
    grid-template-columns: minmax(260px, 0.7fr) minmax(0, 1fr);
    gap: 8px 56px;
    align-content: start;
    padding: calc(10px * var(--d)) calc(26px * var(--d));
    overflow-y: auto;
  }
  .big {
    font-size: 1.15em;
    font-weight: 600;
  }
  table {
    border-collapse: collapse;
    justify-self: start;
    min-width: 560px;
  }
  th {
    text-align: left;
    color: var(--muted);
    font-weight: 500;
  }
  th,
  td {
    padding: calc(5px * var(--d)) 20px calc(5px * var(--d)) 0;
    height: calc(38px * var(--d));
    border-bottom: 1px solid var(--line);
  }
  th {
    height: auto;
  }
  td:last-child {
    min-width: 9em;
    font-weight: 600;
  }
  .hint {
    grid-column: 2;
  }
</style>
