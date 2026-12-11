<script lang="ts">
  import type { Step } from '../lib/api'
  import { codeForDom, describe, GROUPS, isBasic } from '../lib/keycodes'
  import { kb } from '../lib/state.svelte'

  let { capture = $bindable(false) }: { capture?: boolean } = $props()

  let at = $state(0)
  let recording = $state(false)
  const keys = GROUPS.flatMap((g) => g.codes).filter((k) => isBasic(k.code))
  const steps = $derived(kb.macros[at])

  const KINDS = { text: '文字を入力', tap: 'キーを打つ', down: '押したままにする', up: '離す', delay: '待つ' }
  const fresh = (kind: Step['kind']): Step => (kind === 'text' ? { kind, text: '' } : kind === 'delay' ? { kind, ms: 100 } : { kind, code: 4 })

  const summary = (list: Step[]) =>
    list.map((s) => (s.kind === 'text' ? s.text : s.kind === 'delay' ? `${s.ms}ms` : s.kind === 'up' ? '' : describe(s.code).cap)).filter(Boolean).join(' ')

  function record(e: KeyboardEvent, kind: 'down' | 'up') {
    if (!recording || !steps) return
    const code = codeForDom(e.code)
    if (code === undefined || e.repeat) return
    e.preventDefault()
    const last = steps.at(-1)
    if (kind === 'up' && last?.kind === 'down' && last.code === code) steps[steps.length - 1] = { kind: 'tap', code }
    else steps.push({ kind, code })
  }
</script>

<svelte:window onkeydown={(e) => record(e, 'down')} onkeyup={(e) => record(e, 'up')} onblur={() => (recording = false)} />

{#if steps}
  <div class="macros">
    <div class="list scroll">
      {#each kb.macros as m, i (i)}
        <button aria-pressed={at === i} onclick={() => ((at = i), (recording = false))}><b>M{i + 1}</b><span>{summary(m) || '空'}</span></button>
      {/each}
    </div>
    <div class="stack edit">
      <div class="row">
        <h2 class="grow">マクロ {at + 1}</h2>
        <button class="btn" class:main={recording} onclick={(e) => ((recording = !recording), e.currentTarget.blur())}>{recording ? '録画を終える' : 'キー操作を録画'}</button>
        <button class="btn" disabled={!steps.length} onclick={() => (kb.macros[at] = [])}>空にする</button>
      </div>
      <ol class="scroll">
        {#each steps as s, i (s)}
          <li>
            <span class="num">{i + 1}</span>
            <b>{KINDS[s.kind]}</b>
            {#if s.kind === 'text'}
              <input class="field grow" placeholder="半角英数字" bind:value={s.text} />
            {:else if s.kind === 'delay'}
              <span class="row"><input class="field num" type="number" min="1" max="60000" bind:value={s.ms} />ミリ秒</span>
            {:else}
              <select bind:value={s.code}>
                {#each keys as k (k.code)}<option value={k.code}>{k.cap === k.name ? k.cap : `${k.cap}（${k.name}）`}</option>{/each}
              </select>
            {/if}
            <span class="grow"></span>
            <button class="btn" aria-label="上へ" disabled={!i} onclick={() => steps.splice(i - 1, 2, s, steps[i - 1]!)}>↑</button>
            <button class="btn" aria-label="削除" onclick={() => steps.splice(i, 1)}>✕</button>
          </li>
        {:else}
          <p>まだ何もありません。録画するか、下から手順を足してください。キーに割り当てるには「配列」のマクロから M{at + 1} を選びます。</p>
        {/each}
      </ol>
      <div class="row">
        {#each Object.entries(KINDS) as [kind, name] (kind)}
          <button class="btn" onclick={() => steps.push(fresh(kind as Step['kind']))}>＋ {name}</button>
        {/each}
      </div>
    </div>
  </div>
{:else}
  <p class="none">キーボードをつなぐと、ここでマクロを編集できます。</p>
{/if}

<style>
  .macros {
    height: 100%;
    display: grid;
    grid-template-columns: 320px minmax(0, 1fr);
  }
  .list {
    padding: 10px 12px;
    border-right: 1px solid var(--line);
  }
  .list button {
    display: flex;
    gap: 10px;
    width: 100%;
    padding: 5px 10px;
    border-radius: var(--ui-radius);
    text-align: left;
  }
  .list b {
    width: 2.4em;
  }
  .list span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    opacity: 0.75;
  }
  .list button:hover {
    background: var(--field);
  }
  .list button[aria-pressed='true'] {
    background: var(--accent);
    color: var(--accent-ink);
  }
  .edit {
    padding: calc(14px * var(--d)) calc(22px * var(--d));
    min-height: 0;
  }
  ol {
    flex: 1;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 4px 0;
    border-bottom: 1px solid var(--line);
  }
  li > .num {
    width: 1.6em;
    color: var(--muted);
    text-align: right;
  }
  li b {
    width: 10em;
    font-weight: 560;
  }
  li .field.num {
    width: 90px;
  }
  .none {
    padding: 24px;
  }
</style>
