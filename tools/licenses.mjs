// Makes the list of all work of others inside the program, with every license text. The build of the interface puts it into
// the program (About, "Licenses"). `node tools/licenses.mjs file.txt` writes it as text, for the packages.
// It stops if a text is missing, so that no release can go without one.
import { execFileSync } from 'node:child_process'
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { basename, dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const systems = ['x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc', 'universal-apple-darwin', 'x86_64-unknown-linux-gnu']

/** The packages that a finished program contains: no tests, and nothing that only helps to build. */
function rust() {
  const found = new Map()
  for (const system of systems.flatMap((s) => (s === 'universal-apple-darwin' ? ['aarch64-apple-darwin', 'x86_64-apple-darwin'] : [s]))) {
    const text = execFileSync('cargo', ['metadata', '--locked', '--format-version', '1', '--filter-platform', system], { cwd: root, maxBuffer: 2 ** 28, stdio: ['ignore', 'pipe', 'inherit'] })
    const { packages, resolve } = JSON.parse(text)
    const byId = new Map(packages.map((p) => [p.id, p]))
    const nodes = new Map(resolve.nodes.map((n) => [n.id, n]))
    const next = packages.filter((p) => p.name === 'phclean').map((p) => p.id)
    const seen = new Set(next)
    for (const id of next) {
      const p = byId.get(id)
      if (p.source) found.set(id, { name: p.name, version: p.version, license: p.license ?? 'see the text', authors: p.authors, folder: dirname(p.manifest_path) })
      for (const d of nodes.get(id).deps) {
        if (d.dep_kinds.some((k) => k.kind === null) && !seen.has(d.pkg)) {
          seen.add(d.pkg)
          next.push(d.pkg)
        }
      }
    }
  }
  return [...found.values()]
}

function npm() {
  const lock = JSON.parse(readFileSync(join(root, 'app/package-lock.json'), 'utf8'))
  return Object.entries(lock.packages).filter(([at, p]) => at && !p.dev && !p.optional && !p.devOptional && !p.peer).map(([at, p]) => {
    const folder = join(root, 'app', at)
    return { name: at.replace(/^.*node_modules\//, ''), version: p.version, license: p.license, authors: [], folder }
  })
}

const isText = (name) => /^(licen[cs]e|copying|copyright|notice|unlicense)/i.test(name) && !/\.(rs|js|ts|json|html)$/i.test(name)

function texts(folder) {
  return readdirSync(folder, { withFileTypes: true }).filter((e) => isText(e.name)).flatMap((e) => {
    const at = join(folder, e.name)
    return e.isDirectory() ? texts2(at) : [readFileSync(at, 'utf8').replaceAll('\r\n', '\n').trim()]
  }).filter(Boolean)
}
const texts2 = (folder) => readdirSync(folder, { withFileTypes: true }).filter((e) => e.isFile()).map((e) => readFileSync(join(folder, e.name), 'utf8').replaceAll('\r\n', '\n').trim())

const mit = (who) => `MIT License

Copyright (c) ${who}

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.`

/** Some packages name their license and forgot the text. */
function standard(p, all) {
  if (/\bMIT\b/.test(p.license)) return [mit(p.authors.map((a) => a.replace(/ *<.*>/, '')).join(', ') || `the authors of ${p.name}`)]
  const like = { 'BSD-3-Clause': /^Copyright[^]*Neither the name/i, 'MPL-2.0': /^Mozilla Public License Version 2\.0/i, 'Apache-2.0': /^Apache License\s+Version 2\.0/i }[p.license]
  const same = like && all.filter((o) => o.license === p.license).flatMap((o) => o.texts).find((t) => like.test(t))
  if (!same) throw new Error(`${p.name} ${p.version}, ${p.license}: no license text`)
  return [same]
}

/** Parts that no package list names. */
const extra = () => [
  { name: 'The Rust standard library', version: '', license: 'MIT OR Apache-2.0', texts: [mit('The Rust Project Contributors')] },
  { name: 'WebView2 loader (Windows)', version: '', license: 'BSD-3-Clause', texts: [readFileSync(join(root, 'tools/webview2-license.txt'), 'utf8').trim()] },
]

/** `works` name the numbers of their `texts`. Equal texts are there once. */
export function licenses() {
  const all = [...rust(), ...npm()].map((p) => {
    if (!existsSync(p.folder)) throw new Error(`${p.name}: ${p.folder} is missing. Run "npm ci" in app first`)
    return { ...p, texts: texts(p.folder) }
  })
  const list = []
  const number = (text) => (list.includes(text) ? list.indexOf(text) : list.push(text) - 1)
  const works = [...all, ...extra()].toSorted((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0)).map((p) => ({ name: p.name, version: p.version, license: p.license, texts: (p.texts.length ? p.texts : standard(p, all)).map(number) }))
  return { works, texts: list }
}

const title = (w) => `${w.name} ${w.version}`.trim()

export function asText({ works, texts: list }) {
  const line = '-'.repeat(80)
  const users = (n) => works.filter((w) => w.texts.includes(n)).map((w) => `${title(w)}`).join(', ')
  return [
    'PhClean is under the MIT License. It contains the work of others. Each keeps its own license.',
    works.map((w) => `${title(w)}: ${w.license}`).join('\n'),
    ...list.map((text, n) => `${line}\n${users(n)}\n${line}\n\n${text}`),
  ].join('\n\n') + '\n'
}

if (basename(process.argv[1] ?? '') === 'licenses.mjs') {
  const all = licenses()
  if (process.argv[2]) writeFileSync(process.argv[2], asText(all))
  console.log(`${all.works.length} works, ${all.texts.length} texts`)
}
