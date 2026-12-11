<script lang="ts">
  import { onMount } from 'svelte'
  import { api, type Profile } from '../lib/api'
  import { kb } from '../lib/state.svelte'

  let { capture = $bindable(false) }: { capture?: boolean } = $props()

  let list = $state.raw<Profile[]>([])
  let name = $state('')
  let asking = $state('')

  const refresh = async () => (list = (await kb.attempt(api.profiles)) ?? [])
  onMount(refresh)

  async function save(e: SubmitEvent) {
    e.preventDefault()
    const done = await kb.attempt(async () => {
      await api.profileSave(name.trim())
      return true
    })
    if (!done) return
    kb.say(`「${name.trim()}」を保存しました`)
    name = ''
    await refresh()
  }

  async function open(p: Profile) {
    const s = await kb.attempt(() => api.profileLoad(p))
    if (!s) return
    kb.stage(s)
    if (kb.changeCount || kb.macrosChanged) kb.say('変更として読み込みました。確認して書き込んでください')
    else kb.say('キーとマクロは、いまのキーボードと同じです')
  }

  async function remove(p: Profile) {
    asking = ''
    await kb.attempt(() => api.profileDelete(p))
    await refresh()
  }
</script>

<div class="profiles">
  <div class="stack">
    <h2>いまのキーボードを保存</h2>
    <form class="row" onsubmit={save}>
      <input class="field grow" placeholder="名前（例: 仕事用）" maxlength="40" bind:value={name} />
      <button class="btn main" disabled={!name.trim() || kb.busy || kb.link !== 'online'}>保存</button>
    </form>
    <p>キー配列、マクロ、ライトの設定をこのPCに保存します。キーボードに書き込む前には、自動でバックアップも作ります。</p>
    <div><button class="btn" onclick={() => api.openDataFolder()}>保存先のフォルダを開く</button></div>
  </div>
  {#each [['保存したもの', false], ['自動バックアップ', true]] as const as [title, backup] (title)}
    <div class="stack list">
      <h2>{title}</h2>
      <ul class="scroll">
        {#each list.filter((p) => p.backup === backup) as p (p.id)}
          <li>
            <span class="grow">{#if !backup}<b>{p.name}</b>{/if}<span class="num">{p.savedAt}</span></span>
            {#if asking === p.id}
              <button class="btn main" onclick={() => remove(p)}>本当に削除</button>
              <button class="btn" onclick={() => (asking = '')}>やめる</button>
            {:else}
              <button class="btn" onclick={() => open(p)}>読み込む</button>
              <button class="btn" onclick={() => (asking = p.id)}>削除</button>
            {/if}
          </li>
        {:else}
          <p>まだありません。</p>
        {/each}
      </ul>
    </div>
  {/each}
</div>

<style>
  .profiles {
    height: 100%;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 40px;
    padding: calc(18px * var(--d)) calc(26px * var(--d));
  }
  .list {
    min-height: 0;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 0;
    border-bottom: 1px solid var(--line);
  }
  li b {
    display: block;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  li .num {
    color: var(--muted);
  }
</style>
