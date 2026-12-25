const ratio = window.devicePixelRatio
let drawing = 'normal drawing'
let ink = prepare(document.getElementById('map'))
try {
  ink.fillRect(0, 0, 1, 1)
  ink.getImageData(0, 0, 1, 1)
} catch (e) {
  // Seen on a virtual Mac with macOS 27: the system gives no memory of the graphics card. Drawing without it needs a new canvas.
  drawing = `drawing without graphics card, because of ${e.name}`
  const old = document.getElementById('map'), fresh = old.cloneNode()
  old.replaceWith(fresh)
  ink = prepare(fresh, { willReadFrequently: true })
}

function prepare(canvas, options) {
  canvas.width = 1160 * ratio
  canvas.height = 560 * ratio
  return canvas.getContext('2d', options)
}

// 2,000 made-up sizes, always the same: few large ones and many small ones.
const areas = Array.from({ length: 2000 }, (_, i) => ({ name: `Folder ${i}`, size: 1e9 / (i + 1) ** 0.8 }))
let time = performance.now()
const root = d3.treemap().size([1160, 560]).paddingInner(1)(d3.hierarchy({ children: areas }).sum(d => d.size))
const layout_ms = performance.now() - time

function draw(zoom) {
  ink.setTransform(ratio * zoom, 0, 0, ratio * zoom, 0, 0)
  ink.clearRect(0, 0, 1160, 560)
  ink.font = '12px system-ui'
  for (const [i, a] of root.leaves().entries()) {
    const w = a.x1 - a.x0, h = a.y1 - a.y0
    ink.fillStyle = i % 9 ? '#d9d9d6' : '#f2b01e'
    ink.fillRect(a.x0, a.y0, w, h)
    if (w > 60 && h > 18) {
      ink.fillStyle = '#1c1c1c'
      ink.fillText(a.data.name, a.x0 + 4, a.y0 + 14)
    }
  }
  ink.getImageData(0, 0, 1, 1) // waits until the picture is really drawn
}

const middle = list => list.toSorted((a, b) => a - b)[list.length >> 1]
const draws = [], gaps = []
let last, stalled = setTimeout(measureWithoutPictures, 5000)
function frame(now) {
  clearTimeout(stalled)
  if (last) gaps.push(now - last)
  last = now
  const start = performance.now()
  draw(1 + draws.length / 120)
  draws.push(performance.now() - start)
  if (draws.length < 120) requestAnimationFrame(frame)
  else finish()
}

// The system asks for no pictures while the window is hidden, for example behind another one.
function measureWithoutPictures() {
  cancelAnimationFrame(waiting)
  while (draws.length < 120) {
    const start = performance.now()
    draw(1 + draws.length / 120)
    draws.push(performance.now() - start)
  }
  finish()
}

async function finish() {
  draw(1)
  // The page rules must stop the request themselves. A failed request alone would prove nothing.
  let blocked = false
  document.addEventListener('securitypolicyviolation', e => { blocked ||= e.effectiveDirective === 'connect-src' })
  await fetch('https://example.com/').catch(() => {})
  await new Promise(done => setTimeout(done, 200))
  const m = {
    layout_ms, blocked, frames: gaps.length, engine: `${navigator.userAgent} (page ${document.visibilityState}, ${drawing})`,
    draw_ms: middle(draws), slowest_draw_ms: Math.max(...draws),
    frame_ms: middle(gaps) ?? 0, slowest_frame_ms: Math.max(0, ...gaps),
  }
  document.getElementById('result').textContent = await window.__TAURI__.core.invoke('report', { m })
}
const waiting = requestAnimationFrame(frame)
