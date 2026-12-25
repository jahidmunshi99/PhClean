// Behavior of the clickable mockup. Sample data only. This is not application code.
(() => {
  const $ = (s, r = document) => [...r.querySelectorAll(s)]
  const wins = $('.win'), pick = document.getElementById('pick'), stateSel = document.getElementById('state')
  const look = document.getElementById('look'), size = document.getElementById('size')
  const states = JSON.parse(document.getElementById('states').textContent)
  const DISK = 476, FULL = 414.6
  const fmt = n => n < 1 ? Math.round(n * 1000) + ' MB' : n.toFixed(n < 10 ? 2 : 1) + ' GB'
  const int = n => n.toLocaleString('en-US')
  const saved = new Map()
  let timer

  const restore = () => { saved.forEach((html, el) => { el.innerHTML = html }); saved.clear(); $('.bar[hidden]').forEach(b => { b.hidden = false }) }
  const applyState = () => {
    restore()
    const kind = stateSel.value, win = wins.find(w => !w.hidden), s = states[win.dataset.id][kind]
    if (!s) return
    const area = win.querySelector('[data-content]')
    saved.set(area, area.innerHTML)
    area.innerHTML = s
    const bar = win.querySelector('.bar'); if (bar) bar.hidden = true
  }
  let last = ''
  const show = id => {
    if (!wins.some(w => w.dataset.id === id)) id = '03'
    clearInterval(timer); restore(); stateSel.value = 'normal'
    wins.forEach(w => { w.hidden = w.dataset.id !== id })
    pick.value = id
    const win = wins.find(w => !w.hidden)
    $('[data-scan],[data-clean]', win).forEach(run)
    const h = win.querySelector('.veil h2') || win.querySelector('h1')
    const back = last === '17' && id === '16' && win.querySelector('a[href="#17"]')
    last = id
    if (back) back.focus()
    else if (h) { h.tabIndex = -1; h.focus({ preventScroll: true }) }
  }
  // Progress bars move, then the next screen opens.
  const run = p => {
    const clean = 'clean' in p.dataset, bar = p.querySelector('i'); let v = 0
    const total = clean ? selection().files : 4
    const step = () => {
      v = Math.min(100, v + (clean ? 2 : 25))
      bar.style.width = v + '%'; p.setAttribute('aria-valuenow', clean ? v : v / 25)
      if (clean) $('[data-out=done]').forEach(e => { e.textContent = int(Math.round(total * v / 100)) })
      if (v >= 100) { clearInterval(timer); timer = setTimeout(() => { location.hash = clean ? '19' : '07' }, 700) }
    }
    timer = setInterval(step, clean ? 90 : 1500)
  }
  const selection = () => {
    const on = $('input[data-gb]').filter(c => c.checked)
    return { names: on.map(c => c.dataset.name), gb: on.reduce((s, c) => s + +c.dataset.gb, 0), files: on.reduce((s, c) => s + +c.dataset.files, 0) }
  }
  const update = () => {
    const s = selection(), done = Math.max(0, s.gb - 0.02)
    const out = { sel: fmt(s.gb), files: int(s.files), kinds: s.names.length, cleaned: fmt(done), 'cleaned-files': int(Math.max(0, s.files - 3)), after: fmt(61.4 + 3.7 + done) }
    $('.win').filter(w => ['07', '08', '09', '16', '17', '18', '19'].includes(w.dataset.id)).forEach(w => {
      for (const k in out) $(`[data-out="${k}"]`, w).forEach(e => { e.textContent = out[k] })
      $('[data-part=used]', w).forEach(e => { e.style.width = (396.8 - s.gb) / DISK * 100 + '%' })
      $('[data-part=sel]', w).forEach(e => { e.style.width = s.gb / DISK * 100 + '%' })
      $('.zoom path', w).forEach(e => { const a = (FULL - s.gb) / DISK * 1000; e.setAttribute('d', `M${a} 0H${a + Math.max(4, s.gb / DISK * 1000)}L1000 18H0Z`) })
      $('[data-lens]', w).forEach(e => { e.className = s.names.includes(e.dataset.lens) ? 'r' : 'off' })
      $('[data-plan]', w).forEach(e => { e.hidden = !s.names.includes(e.dataset.plan) })
      $('a[href="#16"],a[href="#17"]', w).forEach(a => { if (s.names.length) a.removeAttribute('aria-disabled'); else a.setAttribute('aria-disabled', 'true') })
      $('.disk', w).forEach(d => d.setAttribute('aria-label', `Drive C, 476 GB. 396.8 GB used, 17.8 GB not visible to PhClean, 61.4 GB free. Selected to free: ${out.sel}.`))
    })
  }
  document.addEventListener('change', e => {
    const t = e.target
    if (t.dataset.gb) update()
    if (t.name === 'keep' || 'remove' in t.dataset) {
      const cards = $('.copy')
      cards.forEach(c => {
        const keep = c.querySelector('[name=keep]').checked, box = c.querySelector('[data-remove]')
        c.classList.toggle('keep', keep); box.disabled = keep; if (keep) box.checked = false
        c.querySelector('[data-remove-text]').textContent = keep ? 'This copy stays' : 'Remove this copy'
      })
      const n = cards.filter(c => c.querySelector('[data-remove]').checked).length
      $('[data-out=copies]').forEach(x => { x.textContent = n }); $('[data-out=copy-size]').forEach(x => { x.textContent = (n * 8.4).toFixed(1) + ' MB' })
    }
  })
  document.addEventListener('click', e => {
    const off = e.target.closest('[aria-disabled=true]'); if (off) e.preventDefault()
    const v = e.target.closest('[data-view]')
    if (v) { $('[data-view]').forEach(b => b.setAttribute('aria-pressed', b === v)); $('[data-pane]').forEach(p => { p.hidden = p.dataset.pane !== v.dataset.view }) }
  })
  document.addEventListener('keydown', e => {
    const veil = $('.veil').find(v => !v.closest('.win').hidden); if (!veil) return
    if (e.key === 'Escape') { veil.querySelector('.btns .btn').click() }
    if (e.key === 'Tab') {
      const f = $('.btns .btn', veil), at = f.indexOf(document.activeElement)
      if (e.shiftKey && at <= 0) { e.preventDefault(); f.at(-1).focus() } else if (!e.shiftKey && at === f.length - 1) { e.preventDefault(); f[0].focus() }
    }
  })
  addEventListener('hashchange', () => show(location.hash.slice(1)))
  pick.onchange = () => { location.hash = pick.value }
  stateSel.onchange = applyState
  look.onchange = theme
  size.onchange = () => { const [w, h] = size.value.split('x'); wins.forEach(x => { x.style.width = w + 'px'; x.style.height = h + 'px' }) }
  const media = matchMedia('(prefers-color-scheme: dark)')
  function theme() {
    const host = document.documentElement.dataset.theme
    const dark = look.value === 'auto' ? (host ? host === 'dark' : media.matches) : look.value === 'dark'
    wins.forEach(w => { w.dataset.look = dark ? 'dark' : 'light' }); document.body.dataset.look = dark ? 'dark' : 'light'
  }
  media.addEventListener('change', theme); new MutationObserver(theme).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] })
  theme(); update(); show(location.hash.slice(1) || '01')
})()
