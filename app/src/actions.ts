import { call, failure } from './engine/call'
import type * as T from './engine/types'
import { setUnits } from './format'
import { type Place, get, isBusy, set } from './state'
import { nameSystem } from './text'

/** Where the focus was on each page that the user left, to return to it. */
const left: { place: Place; focus: string | null }[] = []
let focusNext: string | null = null

/** Finds the control that was used on this page before. A page that is still loading asks again when it is complete. */
export function takeFocus(): HTMLElement | null {
  const found = focusNext === null ? null : document.querySelector<HTMLElement>(`[data-key="${CSS.escape(focusNext)}"]`)
  if (found) focusNext = null
  return found
}

export function go(place: Place) {
  const at = document.activeElement?.closest('[data-key]')?.getAttribute('data-key') ?? null
  left.push({ place: get().place, focus: at })
  if (left.length > 50) left.shift()
  focusNext = null
  set({ place, ended: null })
}

/** Back to a page. The focus returns to the control that was used there. */
export function back(place: Place) {
  focusNext = null
  const found = left.findLastIndex((l) => l.place.page === place.page)
  if (found >= 0) {
    focusNext = left[found]?.focus ?? null
    left.length = found
  }
  set({ place })
}

export async function attempt(work: () => Promise<void>) {
  try {
    set({ problem: null })
    await work()
  } catch (e) {
    set({ problem: failure(e) })
  }
}

export async function refresh() {
  const overview = await call('get_overview')
  setUnits(overview.system)
  nameSystem(overview.system)
  set({ overview })
}

/** Applies the look that the user chose. */
export function applySettings(settings: T.Settings) {
  const look = settings.values.theme
  if (look === 'light' || look === 'dark') document.documentElement.dataset.look = look
  else delete document.documentElement.dataset.look
  document.documentElement.dataset.rows = settings.values.rows ?? 'normal'
  set({ settings: settings.values })
}

export async function choose(key: string, value: string) {
  const before = get().settings
  // The answer takes a moment. The control shows the new value at once.
  applySettings({ values: { ...before, [key]: value } })
  try {
    applySettings(await call('set_setting', { key, value }))
  } catch (e) {
    applySettings({ values: before })
    throw e
  }
}

export async function start() {
  const settings = await call('get_settings')
  applySettings(settings)
  await refresh()
  const first = settings.values.welcome !== 'done'
  if (first) set({ place: { page: 'welcome' } })
  else if (get().overview?.recovery) set({ place: { page: 'recovery' } })
  const job = await call('get_job')
  if (isBusy(job)) void follow(job)
  await loadFound()
}

/** Only items of the class SAFE are ticked at the start. */
async function loadFound() {
  const found = await call('get_candidates')
  const picked = new Set(found?.rows.filter((r) => r.class === 'safe' && !r.locked).map((r) => r.id))
  set({ found, picked, without: new Map() })
}

let following = 0

/** Asks for the progress five times a second until the job ends. */
async function follow(first: T.Job | null) {
  const mine = ++following
  let job = first
  set({ job, ended: null })
  while (isBusy(job)) {
    await new Promise((done) => setTimeout(done, 200))
    if (mine !== following) return
    job = await call('get_job')
    set({ job })
  }
  if (job) await finished(job)
}

async function finished(job: T.Job) {
  const page = get().place.page
  if (job.kind === 'quick') {
    if (job.state === 'done') await loadFound()
    await refresh()
    if (page === 'scanning' && job.state !== 'failed') return set({ place: { page: job.state === 'done' ? 'found' : 'dashboard' } })
  }
  if (job.kind === 'deep') {
    if (job.state === 'done') set({ copies: new Map(), keep: new Map(), large: new Map() })
    await refresh()
    if (page === 'scanning' && job.state !== 'failed') {
      const next = lastDeep?.duplicates ? 'duplicates' : 'storage'
      return set({ place: { page: job.state === 'done' ? next : 'dashboard' } })
    }
  }
  if (job.kind === 'clean') {
    await refresh()
    const { tool } = get()
    if (job.run && tool === 'duplicates') set({ copies: new Map(), keep: new Map(), plan: null, trashRefused: false })
    else if (job.run && tool === 'large_files') set({ large: new Map(), plan: null, trashRefused: false })
    else if (job.run) set({ found: null, trashRefused: false, picked: new Set(), without: new Map(), plan: null })
    if (page === 'cleaning' && job.run) return set({ place: { page: 'result', run: job.run } })
  }
  if (page !== 'scanning' && page !== 'cleaning' && job.state !== 'stopped') set({ ended: job })
}

export let lastDeep: T.StartScan | null = null

export async function startScan(args: T.StartScan) {
  const job = await call('start_scan', args)
  if (args.kind === 'deep') lastDeep = args
  go({ page: 'scanning' })
  void follow(job).catch((e: unknown) => set({ problem: failure(e) }))
}

export const pause = () => attempt(async () => set({ job: await call('pause_job') }))
export const resume = () => attempt(async () => set({ job: await call('resume_job') }))
export const cancel = () => attempt(async () => set({ job: await call('cancel_job') }))

/** Waits for the current file and for the Trash, then closes the window. */
export async function stopAndClose() {
  await cancel()
  while (isBusy(await call('get_job'))) await new Promise((done) => setTimeout(done, 100))
  await call('close_app')
}

export function pick(ids: number[], on: boolean) {
  const picked = new Set(get().picked)
  const without = new Map(get().without)
  for (const id of ids) {
    if (on) picked.add(id)
    else picked.delete(id)
    without.delete(id)
  }
  set({ picked, without })
}

/** Leaves one file out of a ticked row, or takes it back in. */
export function leaveOut(row: number, file: T.FileLine, out: boolean) {
  const without = new Map(get().without)
  const files = new Map(without.get(row))
  if (out) files.set(file.id, file.bytes)
  else files.delete(file.id)
  without.set(row, files)
  set({ without })
}

/** Files and bytes that would go, from one row. */
export function chosen(row: T.Row) {
  const { picked, without } = get()
  if (!picked.has(row.id)) return { files: 0, bytes: 0 }
  const out = [...(without.get(row.id)?.values() ?? [])]
  return { files: row.files - out.length, bytes: row.bytes - out.reduce((a, b) => a + b, 0) }
}

/** The engine checks every file once more. Throws if no preview can be made. */
export async function makePlan(method: T.Method) {
  const { found, picked, without, tool, overview, copies, large } = get()
  if (tool !== 'rules') {
    const items = [...(tool === 'duplicates' ? copies : large).keys()]
    const plan = await call('create_plan', { scan: overview?.deep ?? 0, tool, rows: [], without: [], items, method })
    return set({ plan, planUntil: Date.now() + plan.minutes * 60_000 })
  }
  if (!found) throw { code: 'OLD_SCAN', detail: '' }
  const out = [...picked].flatMap((row) => [...(without.get(row)?.keys() ?? [])])
  const plan = await call('create_plan', { scan: found.scan, tool: 'rules', rows: [...picked], without: out, items: [], method })
  set({ plan, planUntil: Date.now() + plan.minutes * 60_000 })
}

export function preview(tool: T.Tool) {
  set({ tool, plan: null })
  go({ page: 'preview' })
}

export async function runPlan(plan: T.Plan, setAside: boolean) {
  const job = await call('execute_plan', { plan: plan.id, set_aside: setAside })
  go({ page: 'cleaning' })
  void follow(job).catch((e: unknown) => set({ problem: failure(e) }))
}
