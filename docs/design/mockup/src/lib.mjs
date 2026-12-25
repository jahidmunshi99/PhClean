import fs from 'node:fs'
const icons = JSON.parse(fs.readFileSync(new URL('./icons.json', import.meta.url)))
/** Decorative Lucide icon. A control with only an icon needs its own aria-label. */
export const i = n => {
  if (!icons[n]) throw new Error('icon not in icons.json: ' + n)
  return `<svg class="i" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${icons[n]}</svg>`
}
export const DISK = { total: 476, used: 396.8, hidden: 17.8, free: 61.4 }
export const gb = n => (n < 1 ? Math.round(n * 1000) + ' MB' : n.toFixed(n < 10 ? 2 : 1) + ' GB')
const pc = n => ((n / DISK.total) * 100).toFixed(2) + '%'

const logo = `<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true"><rect width="16" height="16" rx="3.5" fill="#1557B0"></rect><rect x="3" y="5" width="4" height="6" fill="#FFFFFF"></rect><rect x="8" y="5" width="2" height="6" fill="#FFC247"></rect><rect x="11" y="5" width="2" height="6" fill="#6F9BD6"></rect></svg>`
export const mark = logo
const titlebar = `<div class="title">${logo}<span>PhClean</span><div class="cap" aria-hidden="true"><span>${i('minus')}</span><span>${i('square')}</span><span>${i('x')}</span></div></div>`

const nav = [
  ['dashboard', 'Dashboard', '03', 'layout-dashboard'], ['clean', 'Clean up', '08', 'brush-cleaning'],
  ['dup', 'Duplicates', '10', 'copy'], ['storage', 'Storage', '12', 'chart-bar-stacked'],
  ['bin', 'Recycle Bin', '15', 'trash-2'], ['history', 'History', '20', 'history'], ['settings', 'Settings', '22', 'settings'],
]
const tabSets = {
  clean: [['Junk', '08'], ['Caches', '09']],
  storage: [['Overview', '12'], ['Map', '13'], ['Large files', '14']],
  settings: [['General', '22'], ['Exclusions', '21'], ['Privacy and security', '23'], ['Permissions', '24'], ['About', '25']],
}
export const tabs = (set, at) => `<nav class="tabs" aria-label="${set === 'clean' ? 'Clean up' : set === 'storage' ? 'Storage' : 'Settings'} pages">${tabSets[set].map(([t, id]) => `<a href="#${id}"${id === at ? ' aria-current="page"' : ''}>${t}</a>`).join('')}</nav>`

/** The normal window: side bar, header, scrolling content, action bar. */
export const shell = (at, { head, body, bar = '', over = '' }) => `<div class="frame">${titlebar}<div class="body"><nav class="side" aria-label="Main">${nav.map(([k, t, id, ic]) => `<a href="#${id}"${k === at ? ' aria-current="page"' : ''}${k === 'settings' ? ' class="end"' : ''}>${i(ic)}<span>${t}</span></a>`).join('')}</nav><main class="main"><header class="head">${head}</header><div class="scroll" tabindex="0" role="region" aria-label="Page content" data-content="yes">${body}</div>${bar ? `<div class="bar">${bar}</div>` : '<div></div>'}</main></div></div>${over}`
/** A window without side bar, for first start and recovery. */
export const bare = body => `<div class="frame">${titlebar}<main class="center" data-content="yes"><div class="wrap">${body}</div></main></div>`
export const head = (h, sub, right = '') => `<div class="top"><div><h1>${h}</h1><p class="sub">${sub}</p></div>${right}</div>`

/**
 * Space ledger. The upper bar is the whole disk to scale. The lens below enlarges
 * the part that this tool found. parts: [label, GB, selected]
 */
export const ledger = (parts, { big = false, label = 'Selected to free' } = {}) => {
  const sel = parts.filter(p => p[2]).reduce((s, p) => s + p[1], 0)
  const at = ((DISK.used + DISK.hidden - sel) / DISK.total) * 1000
  const w = Math.max(4, (sel / DISK.total) * 1000)
  return `<div class="ledger${big ? ' big' : ''}" data-ledger="yes"><div class="disk" role="img" aria-label="Drive C, 476 GB. 396.8 GB used, 17.8 GB not visible to PhClean, 61.4 GB free. ${label}: ${gb(sel)}."><i class="u" data-part="used" style="width:${pc(DISK.used - sel)}"></i><i class="x" style="width:${pc(DISK.hidden)}"></i><i class="r" data-part="sel" style="width:${pc(sel)}"></i><i class="f" style="width:${pc(DISK.free)}"></i></div>${parts.length ? `<svg class="zoom" viewBox="0 0 1000 18" preserveAspectRatio="none" aria-hidden="true"><path d="M${at.toFixed(1)} 0H${(at + w).toFixed(1)}L1000 18H0Z"></path></svg><div class="lens" aria-hidden="true">${parts.map(p => `<i class="${p[2] ? 'r' : 'off'}" data-lens="${p[0]}" style="flex-grow:${p[1]}"></i>`).join('')}</div>` : ''}<ul class="keys"><li><span class="sw u"></span>Used <b>396.8 GB</b></li><li><span class="sw x"></span>Not visible to PhClean <b>17.8 GB</b></li><li><span class="sw r"></span>${label} <b data-out="sel">${gb(sel)}</b></li><li><span class="sw f"></span>Free <b>61.4 GB</b></li></ul></div>`
}
export const marks = {
  safe: `<span class="mark safe">${i('circle-check')}Safe to clean</span>`,
  review: `<span class="mark review">${i('eye')}Check first</span>`,
  lock: `<span class="mark lock">${i('lock')}Not cleanable here</span>`,
  wait: `<span class="mark lock">${i('pause')}Skipped, app open</span>`,
}
/** One cleaning category. */
export const row = ({ n, d, k, files, s, on = false }) => {
  const can = k === 'safe' || k === 'review'
  return `<li class="row"><input type="checkbox" aria-label="${n}, ${gb(s)}" data-gb="${s}" data-files="${files}" data-name="${n}"${on ? ' checked="checked"' : ''}${can ? '' : ' disabled="disabled"'}><div class="name"><b>${n}</b><span>${d}</span></div>${marks[k]}<span class="num files sub">${files.toLocaleString('en-US')} files</span><span class="num size">${gb(s)}</span><button type="button" class="icon" aria-label="Show files in ${n}">${i('chevron-right')}</button></li>`
}
export const group = (t, total, rows, note = '') => `<section class="group"><div class="cap"><h2>${t}</h2>${note ? `<span class="sub small">${note}</span>` : ''}<span class="num">${total}</span></div><ul>${rows.map(row).join('')}</ul></section>`
export const note = (kind, ic, html, action = '') => `<div class="note ${kind}">${i(ic)}<div>${html}</div>${action}</div>`
export const link = (id, t, c = '') => `<a class="btn ${c}" href="#${id}">${t}</a>`
export const btn = (t, c = '', extra = '') => `<button type="button" class="btn ${c}"${extra}>${t}</button>`
export const state = (ic, t, d, acts = '') => `<div class="state">${i(ic)}<h2>${t}</h2><p class="sub">${d}</p>${acts ? `<div class="btns">${acts}</div>` : ''}</div>`

/** Squarified treemap in percent. items: [{s: size}], returns the same items with x,y,w,h. */
export const squarify = (items, W = 100, H = 60) => {
  const total = items.reduce((a, b) => a + b.s, 0), scale = (W * H) / total, out = []
  let x = 0, y = 0, w = W, h = H, line = []
  const worst = (l, side) => { const a = l.reduce((p, q) => p + q.s * scale, 0); return Math.max(...l.map(q => { const t = a / side, u = (q.s * scale) / t; return Math.max(t / u, u / t) })) }
  const flush = () => {
    const a = line.reduce((p, q) => p + q.s * scale, 0)
    if (w >= h) { const t = a / h; let yy = y; for (const q of line) { const u = (q.s * scale) / t; out.push({ ...q, x, y: yy, w: t, h: u }); yy += u } x += t; w -= t }
    else { const t = a / w; let xx = x; for (const q of line) { const u = (q.s * scale) / t; out.push({ ...q, x: xx, y, w: u, h: t }); xx += u } y += t; h -= t }
    line = []
  }
  for (const it of [...items].sort((a, b) => b.s - a.s)) {
    const side = Math.min(w, h)
    if (line.length && worst([...line, it], side) > worst(line, side)) flush()
    line.push(it)
  }
  if (line.length) flush()
  return out.map(q => ({ ...q, x: (q.x / W) * 100, w: (q.w / W) * 100, y: (q.y / H) * 100, h: (q.h / H) * 100 }))
}
