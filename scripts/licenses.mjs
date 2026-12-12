// Writes the license texts of everything built into the app: node scripts/licenses.mjs <output file>
import { execFileSync } from 'node:child_process'
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'

const texts = (dir) =>
  readdirSync(dir)
    .filter((f) => /^(licen[cs]e|copying|notice|unlicense)/i.test(f) && statSync(join(dir, f)).isFile())
    .map((f) => readFileSync(join(dir, f), 'utf8').replaceAll('\r\n', '\n').trim())

const meta = JSON.parse(
  execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--filter-platform', 'x86_64-pc-windows-msvc'], { maxBuffer: 1 << 28 }),
)
const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]))
const linked = new Set()
const visit = (id) => {
  if (linked.has(id)) return
  linked.add(id)
  for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null)) visit(d.pkg)
}
visit(meta.packages.find((p) => p.name === 'zoom75-manager').id)

const crates = meta.packages
  .filter((p) => linked.has(p.id) && p.source)
  .map((p) => ({ name: `${p.name} ${p.version}`, license: p.license, url: p.repository, texts: texts(dirname(p.manifest_path)) }))
const web = ['svelte', '@tauri-apps/api', '@fontsource-variable/hanken-grotesk', '@fontsource-variable/martian-mono'].map((name) => {
  const dir = join('node_modules', name)
  const p = JSON.parse(readFileSync(join(dir, 'package.json'), 'utf8'))
  return { name: `${name} ${p.version}`, license: p.license, url: p.repository?.url ?? p.homepage, texts: texts(dir) }
})

const all = [...web, ...crates]
const users = new Map()
for (const p of all) for (const t of p.texts) users.set(t, [...(users.get(t) ?? []), p.name])
const list = all.map((p) => `${p.name}\n  ${p.license ?? 'see its license text'}\n  ${p.url ?? ''}`).join('\n')
const bodies = [...users].map(([t, names]) => `${'='.repeat(78)}\n${names.join(', ')}\n${'-'.repeat(78)}\n${t}`).join('\n\n')
writeFileSync(process.argv[2], `ZOOM75 Manager includes the following software.\n\n${list}\n\n${bodies}\n`)
console.log(`${all.length} packages, ${all.filter((p) => !p.texts.length).length} without a license file:`, all.filter((p) => !p.texts.length).map((p) => `${p.name} (${p.license})`).join(', '))
