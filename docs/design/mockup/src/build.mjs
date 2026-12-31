// Builds the clickable mockup and docs/design/SCREENS.md from the same source.
// Usage: node build.mjs [folder for canvas artboards]
import fs from 'node:fs'
import path from 'node:path'
import { state, i } from './lib.mjs'
import { screensA } from './screens-a.mjs'
import { screensB } from './screens-b.mjs'

const here = new URL('.', import.meta.url)
const screens = [...screensA, ...screensB]
const bin = screens.find(s => s.id === '15')
screens.find(s => s.id === '17b').html = bin.html + screens.find(s => s.id === '17b').over
const css = fs.readFileSync(new URL('style.css', here), 'utf8')
const js = fs.readFileSync(new URL('behavior.js', here), 'utf8')
const kinds = ['empty', 'loading', 'error']
const plain = t => state('info', 'This state', t)

const states = Object.fromEntries(screens.map(s => [s.id, Object.fromEntries(kinds.map(k => [k, Array.isArray(s.st[k]) ? state(...s.st[k]) : plain(s.st[k])]))]))
const groups = [...new Set(screens.map(s => s.group))]
const label = s => (s.id === '00' ? '' : s.id + ' ') + s.name
const options = groups.map(g => `<optgroup label="${g}">${screens.filter(s => s.group === g).map(s => `<option value="${s.id}">${label(s)}</option>`).join('')}</optgroup>`).join('')
const page = `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>PhClean mockup</title>
<meta name="claude:search" content="Clickable design mockup of the PhClean desktop app with sample data, all 26 screens in light and dark.">
<style>
body{margin:0;background:#C9D0D9;color:#111418;font:14px/20px system-ui,sans-serif}
body[data-look=dark]{background:#0B0D10;color:#F1F3F5}
.mockbar{display:flex;flex-wrap:wrap;gap:8px 20px;align-items:center;padding:12px 16px}
.mockbar label{display:flex;gap:8px;align-items:center}
.mockbar select{font:inherit;min-height:36px;padding:0 8px;max-width:260px}
.mockbar p{margin:0 0 0 auto}
.stage{padding:8px 16px 32px;overflow-x:auto}
.stage .win{margin:0 auto}
[hidden]{display:none!important}
${css}</style>
</head>
<body>
<div class="mockbar" role="region" aria-label="Mockup controls"><label>Screen <select id="pick">${options}</select></label><label>State <select id="state"><option value="normal">Normal</option><option value="empty">Empty</option><option value="loading">Loading</option><option value="error">Error</option></select></label><label>Theme <select id="look"><option value="auto">Automatic</option><option value="light">Light</option><option value="dark">Dark</option></select></label><label>Window <select id="size"><option value="1200x800">1200 by 800</option><option value="960x640">960 by 640</option><option value="800x560">800 by 560, smallest</option></select></label><p>Mockup with sample data. It cannot touch your files.</p></div>
<div class="stage">
${screens.map(s => `<div class="win" data-id="${s.id}" hidden>${s.html}</div>`).join('\n')}
</div>
<script type="application/json" id="states">${JSON.stringify(states).replace(/</g, '\\u003c')}</script>
<script>
${js}</script>
</body>
</html>
`
fs.writeFileSync(new URL('../phclean-mockup.html', here), page)

const stateText = v => Array.isArray(v) ? `**${v[1]}.** ${v[2]}` + (v[3] ? ' Actions: ' + [...v[3].matchAll(/<(?:a|button)[^>]*>(.*?)<\/(?:a|button)>/g)].map(m => m[1].replace(/<[^>]+>/g, '')).join(', ') + '.' : '') : v
const md = `# Screen-by-screen design

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 2

Every screen is shown with sample data in light and dark. The clickable version is [phclean-mockup.html](mockup/phclean-mockup.html): download it and open it in a browser. Its **State** list shows the empty, loading and error state of each screen, and **Window** shows the smaller sizes.

This file is made from the mockup's source by \`node docs/design/mockup/src/build.mjs\`. Change the text there, not here.

**The app differs from these pictures in some details.** Among others it has no update check, and the settings hold a depth for scans and a technical log. Each difference has its reason in the decisions [0014](../decisions/0014-details-from-the-interface.md), [0016](../decisions/0016-details-from-the-packages.md) and [0017](../decisions/0017-details-from-the-audit.md).

Rules that hold for every screen are in [UI_UX_SPECIFICATION.md](UI_UX_SPECIFICATION.md) and [INTERACTIONS.md](INTERACTIONS.md) and are not repeated.

${groups.filter(g => g !== 'Design system').map(g => `**${g}:** ` + screens.filter(s => s.group === g).map(s => `[${label(s)}](#${label(s).toLowerCase().replace(/[^a-z0-9 ]/g, '').replace(/ /g, '-')})`).join(', ')).join('\n\n')}

${screens.filter(s => s.doc).map(s => { const d = s.doc; return `## ${label(s)}

| Light | Dark |
|---|---|
| ![${s.name}, light](mockup/pictures/${s.id}-${s.slug}-light.webp) | ![${s.name}, dark](mockup/pictures/${s.id}-${s.slug}-dark.webp) |

**Purpose.** ${d.purpose}

**Layout.** ${d.layout}

**Components.** ${d.parts}

**Interactions.**

${d.act.map(a => '- ' + a).join('\n')}

**Navigation.** ${d.nav}

| State | What the user sees |
|---|---|
| Empty | ${stateText(s.st.empty)} |
| Loading | ${stateText(s.st.loading)} |
| Error | ${stateText(s.st.error)} |

**Accessibility.** ${d.a11y}

**Small windows.** ${d.small}
` }).join('\n')}`
fs.writeFileSync(new URL('../../SCREENS.md', here), md)

const out = process.argv[2]
if (out) {
  const file = s => (s.id === '03' ? 'Main' : 'S' + s.id + '-' + s.slug)
  const root = path.join(out, 'project'); fs.rmSync(root, { recursive: true, force: true }); fs.mkdirSync(root, { recursive: true })
  const boards = {}, order = [], notes = {}
  for (const dark of [false, true]) {
    const page = dark ? 'dark' : 'light', tail = dark ? '-dark' : ''
    let y = 0
    for (const g of groups) {
      const list = screens.filter(s => s.group === g)
      notes[`${page}-${groups.indexOf(g)}`] = { x: 0, y: y - 240, text: g, kind: 'title1', maxW: 1200, page }
      list.forEach((s, k) => {
        const f = file(s) + tail + '.dc.html'
        const html = s.html.replace(/href="#(\d+b?)"/g, (m, id) => { const t = screens.find(q => q.id === id); return `href="${file(t)}${tail}.dc.html"` }).replace(/ tabindex="[^"]*"/g, '')
        fs.writeFileSync(path.join(root, f), `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>${label(s)}</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<style>
body{margin:0}
[hidden]{display:none!important}
${css}</style>
</helmet>
<div class="win" data-look="${page}" style="width: 1200px; height: 800px">${html}</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1200,"height":800}}'>
class Component extends DCLogic {
renderVals() { return {}; }
}
</script>
</body>
</html>
`)
        boards[f] = { x: k * 1280, y, w: 1200, h: 800, title: label(s), page, is_interactive: true }; order.push(f)
      })
      y += 1160
    }
  }
  fs.writeFileSync(path.join(root, 'canvas.json'), JSON.stringify({ v: 3, createdOnFiles: { v: 1, at: new Date().toISOString() }, title: 'PhClean screens', launch: { view: 'canvas', page: 'light' }, pages: [{ id: 'light', name: 'Light' }, { id: 'dark', name: 'Dark' }], boards, order, notes, designSystems: [] }, null, 1))
}
console.log(screens.length, 'screens')
