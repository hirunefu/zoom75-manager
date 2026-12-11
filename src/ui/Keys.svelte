<script lang="ts">
  import { combo, describe, GROUPS, inner, isBasic, layerTap, MOD_BITS, modTap, search, type Code } from '../lib/keycodes'
  import { KEYS, KNOB } from '../lib/layout'
  import { kb } from '../lib/state.svelte'

  let { capture = $bindable(false) }: { capture?: boolean } = $props()

  let query = $state('')
  let group = $state('basic')
  let advance = $state(false)
  let mods = $state(0)

  const spot = $derived(kb.selected)
  const code = $derived(spot ? kb.code(spot.row, spot.col) : 0)
  const base = $derived(inner(code))
  const codes = $derived<Code[]>(query.trim() ? search(query) : GROUPS.find((g) => g.id === group)!.codes)

  function assign(value: number) {
    const at = spot
    if (!at) return
    kb.assign(at, value)
    if (!advance) return
    const i = KEYS.findIndex((k) => k.row === at.row && k.col === at.col)
    const next = KEYS[i + 1]
    if (i >= 0 && next) kb.selected = { row: next.row, col: next.col }
  }
</script>

<div class="keys">
  <div class="stack side scroll">
    {#if spot}
      {@const was = kb.original(spot.row, spot.col)}
      <div>
        <h2>{describe(code).name}</h2>
        {#if was !== code}<p>いまのキーボードでは「{describe(was).name}」</p>{/if}
      </div>
      <div class="row wrap">
        <button class="btn grow" class:on={capture} onclick={(e) => ((capture = !capture), e.currentTarget.blur())}>{capture ? 'キーを押してください' : '押して割り当て'}</button>
        {#if kb.layer > 0}<button class="btn grow" onclick={() => assign(1)}>下のレイヤーと同じ</button>{/if}
        <button class="btn grow" onclick={() => assign(0)}>何もしない</button>
      </div>
      {#if isBasic(base) && base < 0xe0}
        <div class="stack tight">
          <p>修飾キーと組み合わせる</p>
          <div class="row">
            {#each MOD_BITS as m (m.bit)}
              <button class="btn grow" class:on={mods & m.bit} aria-pressed={!!(mods & m.bit)} onclick={() => (mods ^= m.bit)}>{m.name}</button>
            {/each}
          </div>
          <div class="row">
            <button class="btn grow" disabled={!mods} onclick={() => assign(combo(mods, base))}>同時に押す</button>
            <button class="btn grow" disabled={!mods} onclick={() => assign(modTap(mods, base))}>長押しのとき</button>
          </div>
          <div class="row">
            <span class="grow">長押しで<br />レイヤー</span>
            {#each [1, 2, 3, 4, 5] as l (l)}
              <button class="btn mini" onclick={() => assign(layerTap(l, base))}>{l}</button>
            {/each}
          </div>
        </div>
      {/if}
    {:else}
      <h2>変えたいキーを選んでください</h2>
      <p>上のキーボードでキーをクリックし、右の一覧から新しい動作を選びます。書き込むまでキーボードは変わりません。</p>
    {/if}
    <div class="stack tight knob">
      <p>音量ノブを付けている場合</p>
      <div class="row">
        {#each KNOB as k (k.name)}
          <button class="btn grow" class:on={spot?.row === k.row && spot.col === k.col} title={describe(kb.effective(k.row, k.col).code).name} onclick={() => (kb.selected = { row: k.row, col: k.col })}>{k.name}</button>
        {/each}
      </div>
    </div>
  </div>

  <div class="stack list">
    <div class="row">
      <input class="field find" type="search" placeholder="検索（例: 音量、F13）" bind:value={query} onkeydown={(e) => e.key === 'Enter' && codes[0] && assign(codes[0].code)} />
      <div class="row tabs" class:dim={query.trim()}>
        {#each GROUPS as g (g.id)}
          <button aria-pressed={group === g.id} onclick={() => ((group = g.id), (query = ''))}>{g.title}</button>
        {/each}
      </div>
      <span class="grow"></span>
      <label class="switch"><input type="checkbox" bind:checked={advance} />次のキーへ進む</label>
    </div>
    <div class="codes scroll">
      {#each codes as k (k.code)}
        <button class="code" class:on={spot && k.code === code} disabled={!spot} title={k.name} onclick={() => assign(k.code)}>
          <b>{k.cap || 'なし'}</b>
          {#if k.cap !== k.name && (query.trim() || ['layer', 'device', 'media', 'macro', 'mouse'].includes(group))}<small>{k.name}</small>{/if}
        </button>
      {:else}
        <p>「{query}」に合うキーはありません。</p>
      {/each}
    </div>
  </div>
</div>

<style>
  .keys {
    height: 100%;
    display: grid;
    grid-template-columns: 320px minmax(0, 1fr);
  }
  .side {
    padding: calc(16px * var(--d)) calc(22px * var(--d));
    border-right: 1px solid var(--line);
  }
  .tight {
    gap: 6px;
  }
  .knob {
    margin-top: auto;
  }
  .knob .btn,
  .side .row .btn {
    padding-inline: 6px;
  }
  .wrap {
    flex-wrap: wrap;
  }
  .wrap .btn {
    flex: 1 0 auto;
  }
  .mini {
    width: 32px;
  }
  .list {
    padding: calc(14px * var(--d)) calc(22px * var(--d)) 0;
    min-height: 0;
  }
  .find {
    flex: 0 0 200px;
  }
  .tabs {
    gap: 0;
  }
  .tabs button {
    padding: 4px 7px;
    border-radius: var(--ui-radius);
    color: var(--muted);
    white-space: nowrap;
  }
  .tabs button:hover {
    color: var(--ink);
  }
  .tabs:not(.dim) button[aria-pressed='true'] {
    color: var(--ink);
    font-weight: 650;
    box-shadow: inset 0 -2px var(--accent);
    border-radius: 0;
  }
  .switch {
    white-space: nowrap;
  }
  .codes {
    flex: 1;
    display: flex;
    flex-wrap: wrap;
    align-content: flex-start;
    gap: 6px;
    padding: 3px 3px 16px;
    margin: 0 -3px;
  }
  .code {
    min-width: 46px;
    min-height: 42px;
    padding: 5px 10px;
    border-radius: var(--ui-radius);
    background: var(--field);
    box-shadow: inset 0 -2px color-mix(in oklab, var(--ink) 12%, transparent);
    text-align: left;
    transition: transform var(--spring-ms) var(--spring);
  }
  .code b {
    display: block;
    font-family: var(--legend-font), 'Noto Sans JP';
    font-weight: 600;
    text-align: center;
  }
  .code:has(small) b {
    text-align: left;
  }
  .code small {
    display: block;
    color: var(--muted);
    font-size: 0.82em;
  }
  .code:hover:not(:disabled) {
    background: color-mix(in oklab, var(--ink) 14%, var(--field));
  }
  .code:active:not(:disabled) {
    transform: translateY(2px);
    transition-duration: 0.05s;
  }
  .code:disabled {
    opacity: 0.6;
  }
  .code.on {
    background: var(--accent);
    color: var(--accent-ink);
  }
  .code.on small {
    color: inherit;
  }
</style>
