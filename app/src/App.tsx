import { BrushCleaning, History as Clock, LayoutDashboard, type LucideIcon } from 'lucide-react'
import { type KeyboardEvent, useEffect, useState } from 'react'
import { attempt, go, start, stopAndClose } from './actions'
import { Ask } from './parts/Ask'
import { Button, Icon, Loading, Note, Progress, Rich, problemText } from './parts/basics'
import { Clean, Files } from './pages/Clean'
import { Cleaning, Result } from './pages/Cleaning'
import { Dashboard } from './pages/Dashboard'
import { History, RunFiles } from './pages/History'
import { PlanFiles, Preview } from './pages/Preview'
import { Found, Quick, Scanning } from './pages/Scan'
import { type PageName, type Place, isBusy, set, useApp } from './state'
import { t } from './text'

type Entry = { page: PageName; name: string; icon: LucideIcon; pages: PageName[] }

const entries: Entry[] = [
  { page: 'dashboard', name: t('nav.dashboard'), icon: LayoutDashboard, pages: ['dashboard', 'quick', 'scanning', 'found'] },
  { page: 'junk', name: t('nav.clean'), icon: BrushCleaning, pages: ['junk', 'caches', 'files', 'preview', 'plan-files', 'cleaning', 'result'] },
  { page: 'history', name: t('nav.history'), icon: Clock, pages: ['history', 'run-files'] },
]

function Shown({ place }: { place: Place }) {
  switch (place.page) {
    case 'dashboard': return <Dashboard />
    case 'quick': return <Quick />
    case 'scanning': return <Scanning />
    case 'found': return <Found />
    case 'junk': return <Clean caches={false} />
    case 'caches': return <Clean caches />
    case 'files': return <Files id={place.row ?? -1} />
    case 'preview': return <Preview />
    case 'plan-files': return <PlanFiles />
    case 'cleaning': return <Cleaning />
    case 'result': return <Result id={place.run ?? ''} />
    case 'history': return <History id={place.run} />
    case 'run-files': return <RunFiles id={place.run ?? ''} />
  }
}

/** Arrow keys inside the side bar and the tabs. Tab still reaches each entry. */
function arrows(e: KeyboardEvent<HTMLElement>) {
  const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key]
  const list = (e.target as HTMLElement).closest('[data-arrows]')
  if (!step || !list) return
  const links = [...list.querySelectorAll<HTMLElement>('a')]
  const at = links.indexOf(e.target as HTMLElement)
  if (at < 0) return
  e.preventDefault()
  links[(at + step + links.length) % links.length]?.focus()
}

/** F6 jumps between side bar, content and action bar. */
function jump(back: boolean) {
  const areas = [document.querySelector('.side'), document.querySelector('.scroll'), document.querySelector('.bar')].filter((a) => a !== null)
  const at = areas.findIndex((a) => a.contains(document.activeElement))
  const next = areas[(at + (back ? -1 : 1) + areas.length) % areas.length]
  const target = next?.matches('[tabindex]') ? next : next?.querySelector('a[aria-current], a, button:not(:disabled), input')
  if (target instanceof HTMLElement) target.focus()
}

function shortcuts(e: globalThis.KeyboardEvent) {
  // A dialog must be answered first.
  if (document.querySelector('dialog[open]')) return
  if (e.key === 'F6') {
    e.preventDefault()
    return jump(e.shiftKey)
  }
  if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey) return
  const entry = /^[1-7]$/.test(e.key) ? entries[Number(e.key) - 1] : undefined
  if (entry) {
    e.preventDefault()
    go({ page: entry.page })
  }
  if (e.key === 'f') {
    const search = document.querySelector<HTMLInputElement>('[data-search]')
    e.preventDefault()
    search?.focus()
  }
}

/** The running job, on every page but its own. */
function JobLine() {
  const { job, place } = useApp()
  if (!job || !isBusy(job)) return null
  const page = job.kind === 'clean' ? 'cleaning' : 'scanning'
  if (place.page === page) return null
  const max = job.total ?? job.parts.length
  const value = job.total === null ? job.parts.filter((p) => p.state === 'done').length : job.files
  const name = job.state === 'paused' ? t('job.paused') : t(`job.${job.kind}`)
  return (
    <button type="button" className="job" onClick={() => go({ page })}>
      <span>{name}</span>
      <Progress label={name} value={value} max={max} />
    </button>
  )
}

function Ended() {
  const { ended } = useApp()
  if (!ended) return null
  const clean = ended.kind === 'clean'
  const text = ended.state === 'failed' ? t('ended.failed') : t(clean ? 'ended.clean' : 'ended.scan')
  const show = () => go(ended.state === 'failed' ? { page: clean ? 'cleaning' : 'scanning' } : clean ? { page: 'result', run: ended.run ?? '' } : { page: 'found' })
  return <Note action={<Button look="quiet" onClick={show}>{t('ended.show')}</Button>}><span role="status">{text}</span></Note>
}

/** The window asks this when the user closes it during a cleaning. */
function AskClose() {
  const [asking, setAsking] = useState(false)
  useEffect(() => {
    const ask = () => setAsking(true)
    addEventListener('ask-close', ask)
    return () => removeEventListener('ask-close', ask)
  }, [])
  if (!asking) return null
  return (
    <Ask question={t('close.ask')} act={t('close.act')} acting={t('close.acting')} no={t('close.keep')} onNo={() => setAsking(false)} onYes={stopAndClose}>
      <p>{t('close.ask.text')}</p>
    </Ask>
  )
}

export function App() {
  const { place, overview, problem } = useApp()
  useEffect(() => {
    void attempt(start)
    document.addEventListener('keydown', shortcuts)
    return () => document.removeEventListener('keydown', shortcuts)
  }, [])
  const failed = problem && problemText(problem)
  return (
    // The handler only adds arrow keys to links that work without it.
    // oxlint-disable-next-line jsx-a11y/no-static-element-interactions
    <div className="frame" onKeyDown={arrows}>
      <section className="notices" aria-label={t('notices')}>
        {overview?.practice && <p className="practice"><Rich text={t('practice')} /></p>}
        {overview?.administrator && <Note kind="warn"><Rich text={t('administrator')} /></Note>}
        {overview?.damaged && <Note kind="warn"><Rich text={t('damaged')} /></Note>}
        {failed && <Note kind="err" action={<Button onClick={() => set({ problem: null })}>{t('close')}</Button>}><b>{failed.title}.</b> {failed.text}</Note>}
        <Ended />
      </section>
      <AskClose />
      <div className="body">
        <nav className="side" data-arrows aria-label={t('nav')}>
          {entries.map((n) => (
            <a key={n.page} href={`#${n.page}`} title={n.name} aria-current={n.pages.includes(place.page) ? 'page' : undefined} onClick={(e) => { e.preventDefault(); go({ page: n.page }) }}>
              <Icon as={n.icon} /><span>{n.name}</span>
            </a>
          ))}
          <JobLine />
        </nav>
        {overview || problem ? <Shown key={`${place.page}/${place.row ?? ''}/${place.run ?? ''}`} place={place} /> : <main className="main"><Loading title={t('dashboard.loading')} /></main>}
      </div>
    </div>
  )
}
