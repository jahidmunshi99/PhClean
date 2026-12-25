// Checks the documents: links, anchors, required files, states, requirement IDs and the generated design files.
// Usage: node tools/check-docs.mjs      Needs Node.js 22 or later and no packages. Changes nothing.
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const read = f => fs.readFileSync(path.join(root, f), 'utf8').replaceAll('\r\n', '\n')
const problems = []
const report = (file, text) => problems.push(`${file}: ${text}`)

const files = fs.readdirSync(root, { recursive: true, withFileTypes: true })
  .filter(e => e.isFile())
  .map(e => path.relative(root, path.join(e.parentPath, e.name)).replaceAll('\\', '/'))
  .filter(f => !/(^|\/)(\.git|node_modules|target)\//.test(f))
const documents = files.filter(f => f.endsWith('.md'))
// Links inside code are examples, not links.
const prose = f => read(f).replace(/^```[\s\S]*?^```/gm, '').replace(/`[^`\n]*`/g, '')

// 1. Files the project promises to have.
const required = [
  'README.md', 'LICENSE', 'CONTRIBUTING.md', 'CODE_OF_CONDUCT.md', 'SECURITY.md', 'PRIVACY.md', 'CHANGELOG.md', 'SUPPORT.md',
  'THIRD_PARTY_LICENSES.md', 'docs/README.md', 'docs/REQUIREMENTS.md', 'docs/ROADMAP.md', 'docs/REPOSITORY.md',
  'docs/CROSS_PLATFORM_COMPATIBILITY.md', 'docs/ERROR_HANDLING.md', 'docs/TESTING_STRATEGY.md', 'docs/PERFORMANCE_BENCHMARKS.md',
  'docs/BUILD_AND_RELEASE.md', 'docs/INSTALLATION.md', 'docs/TROUBLESHOOTING.md', 'docs/architecture/ARCHITECTURE.md',
  'docs/architecture/TECH_STACK.md', 'docs/architecture/SECURITY_ARCHITECTURE.md', 'docs/architecture/CLEANING_SAFETY_POLICY.md',
  'docs/architecture/DUPLICATE_DETECTION_DESIGN.md', 'docs/architecture/STORAGE_ANALYZER_DESIGN.md', 'docs/design/UI_UX_SPECIFICATION.md',
]
for (const f of required) if (!files.includes(f)) report(f, 'required file is missing')
if (!read('LICENSE').includes('Copyright (c) 2026 Proghive')) report('LICENSE', 'copyright line changed')

// 2. Links between documents, and headings they point to. The web is not contacted.
const slug = h => h.replace(/\[([^\]]*)\]\([^)]*\)/g, '$1').trim().toLowerCase().replace(/[^\p{L}\p{N}\p{M}_\- ]/gu, '').replaceAll(' ', '-')
const headings = new Map()
const anchors = f => {
  if (!headings.has(f)) {
    const seen = new Map()
    headings.set(f, new Set([...read(f).replace(/^```[\s\S]*?^```/gm, '').matchAll(/^#{1,6} (.+)$/gm)].map(m => {
      const s = slug(m[1]), n = seen.get(s) ?? 0
      seen.set(s, n + 1)
      return n ? `${s}-${n}` : s
    })))
  }
  return headings.get(f)
}
let links = 0
for (const f of documents) {
  for (const [, target] of prose(f).matchAll(/\]\(([^)\s]+(?:\([^)\s]*\)[^)\s]*)*)\)/g)) {
    if (/^(https?:|mailto:)/.test(target)) continue
    links++
    const [place, anchor] = target.split('#')
    const to = place ? path.posix.normalize(path.posix.join(path.posix.dirname(f), decodeURI(place))) : f
    if (!fs.existsSync(path.join(root, to))) report(f, `dead link ${target}`)
    else if (anchor && to.endsWith('.md') && !anchors(to).has(anchor)) report(f, `no heading for ${target}`)
  }
}

// 3. Every document can be reached from the list of documents.
const reached = new Set(['README.md', 'docs/README.md'])
for (const f of reached) {
  for (const [, target] of prose(f).matchAll(/\]\(([^)#\s]+\.md)[^)]*\)/g)) {
    if (/^https?:/.test(target)) continue
    const to = path.posix.normalize(path.posix.join(path.posix.dirname(f), target))
    if (fs.existsSync(path.join(root, to))) reached.add(to)
  }
}
for (const f of documents) if (!reached.has(f) && !f.startsWith('.github/')) report(f, 'no other document leads here')

// 4. Only the agreed states are used in the tracker.
const states = /^(NOT STARTED|IN PROGRESS|BLOCKED|PROPOSED|READY FOR REVIEW|APPROVED|COMPLETED|DEFERRED)\b/
const phases = [...read('docs/project/PHASE_TRACKER.md').matchAll(/^\| \d+ [^|]+\| ([^|]+) \| ([^|]*)\|$/gm)]
if (phases.length !== 11) report('docs/project/PHASE_TRACKER.md', `${phases.length} phases instead of 11`)
for (const [, state, evidence] of phases) {
  if (!states.test(state)) report('docs/project/PHASE_TRACKER.md', `unknown state "${state}"`)
  if (/^(APPROVED|COMPLETED)/.test(state) && !evidence.trim()) report('docs/project/PHASE_TRACKER.md', `"${state}" without evidence`)
}

// 5. Every requirement is in the matrix.
const ids = text => new Set([...text.matchAll(/^\| ((?:DSH|JNK|CCH|DUP|STO|LRG|TRS|HIS|SET|SAF|NFR)-\d\d) \|/gm)].map(m => m[1]))
const wanted = ids(read('docs/REQUIREMENTS.md')), matrix = ids(read('docs/project/TRACEABILITY.md'))
for (const id of wanted) if (!matrix.has(id)) report('docs/project/TRACEABILITY.md', `${id} is missing`)
for (const id of matrix) if (!wanted.has(id)) report('docs/project/TRACEABILITY.md', `${id} is not a requirement`)

// 6. The mockup and the screen document match their source.
const copy = fs.mkdtempSync(path.join(os.tmpdir(), 'phclean-docs-'))
try {
  fs.cpSync(path.join(root, 'docs/design/mockup/src'), path.join(copy, 'mockup/src'), { recursive: true })
  execFileSync(process.execPath, [path.join(copy, 'mockup/src/build.mjs')], { stdio: 'pipe' })
  for (const f of ['SCREENS.md', 'mockup/phclean-mockup.html']) {
    if (fs.readFileSync(path.join(copy, f), 'utf8') !== read(`docs/design/${f}`)) report(`docs/design/${f}`, 'differs from its source, run docs/design/mockup/src/build.mjs')
  }
} finally {
  fs.rmSync(copy, { recursive: true, force: true })
}

if (problems.length) {
  console.error(problems.join('\n') + `\n\n${problems.length} problems`)
  process.exit(1)
}
console.log(`${documents.length} documents, ${links} links between them, ${wanted.size} requirements: no problems`)
