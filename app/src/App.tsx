import { BrushCleaning, ChartBarStacked, Copy, History as Clock, LayoutDashboard, type LucideIcon, Settings as Gear, Trash2 } from 'lucide-react'
import { type KeyboardEvent, useEffect, useState } from 'react'
import { attempt, go, lastDeep, refresh, start, stopAndClose } from './actions'
import { call } from './engine/call'
import { Ask } from './parts/Ask'
import { Button, Icon, Loading, Note, Progress, Rich, problemText } from './parts/basics'
import { Clean, Files } from './pages/Clean'
import { Cleaning, Result } from './pages/Cleaning'
import { Dashboard } from './pages/Dashboard'
import { Deep } from './pages/Deep'
import { Compare, Duplicates } from './pages/Duplicates'
import { Recovery, Setup, Welcome } from './pages/First'
import { History, RunFiles } from './pages/History'
import { PlanFiles, Preview } from './pages/Preview'
import { Found, Quick, Scanning } from './pages/Scan'
import { About, Access, Exclusions, Privacy, Settings } from './pages/Settings'
import { Large, Storage, StorageMap } from './pages/Storage'
import { Trash } from './pages/Trash'
import { type PageName, type Place, get, isBusy, set, useApp } from './state'
import { t } from './text'

type Entry = { page: PageName; name: string; icon: LucideIcon; pages: PageName[] }

const entries: Entry[] = [
  { page: 'dashboard', name: t('nav.dashboard'), icon: LayoutDashboard, pages: ['dashboard', 'quick', 'deep', 'scanning', 'found'] },
  { page: 'junk', name: t('nav.clean'), icon: BrushCleaning, pages: ['junk', 'caches', 'files', 'preview', 'plan-files', 'cleaning', 'result'] },
  { page: 'duplicates', name: t('nav.duplicates'), icon: Copy, pages: ['duplicates', 'copies'] },
  { page: 'storage', name: t('nav.storage'), icon: ChartBarStacked, pages: ['storage', 'map', 'large'] },
  { page: 'trash', name: '', icon: Trash2, pages: ['trash'] },
  { page: 'history', name: t('nav.history'), icon: Clock, pages: ['history', 'run-files'] },
  { page: 'settings', name: t('nav.settings'), icon: Gear, pages: ['settings', 'exclusions', 'privacy', 'access', 'about'] },
]

/** Pages without the side bar. */
const alonePages: PageName[] = ['welcome', 'setup', 'recovery']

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
    case 'deep': return <Deep />
    case 'duplicates': return <Duplicates />
    case 'copies': return <Compare id={place.row ?? -1} />
    case 'storage': return <Storage />
    case 'map': return <StorageMap start={place.row} />
    case 'large': return <Large kind={place.kind} />
    case 'trash': return <Trash />
    case 'settings': return <Settings />
    case 'exclusions': return <Exclusions />
    case 'privacy': return <Privacy />
    case 'access': return <Access />
    case 'about': return <About />
    case 'welcome': return <Welcome />
    case 'setup': return <Setup />
    case 'recovery': return <Recovery />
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
  const alone = alonePages.includes(get().place.page)
  const entry = alone ? undefined : /^[1-7]$/.test(e.key) ? entries[Number(e.key) - 1] : e.key === ',' ? entries.at(-1) : undefined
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

/** Files without a record cannot be put back by PhClean. In the Trash, the user can look through them. */
function Leftovers({ count }: { count: number }) {
  const [moving, setMoving] = useState(false)
  const move = async () => {
    setMoving(true)
    await attempt(async () => {
      await call('trash_leftovers')
      await refresh()
    })
    setMoving(false)
  }
  return <Note kind="warn" action={<Button disabled={moving} onClick={() => void move()}>{t('leftovers.act')}</Button>}><Rich text={t('leftovers', { count })} /></Note>
}

function Ended() {
  const { ended } = useApp()
  if (!ended) return null
  const clean = ended.kind === 'clean'
  const text = ended.state === 'failed' ? t('ended.failed') : t(clean ? 'ended.clean' : 'ended.scan')
  const show = () => go(ended.state === 'failed' ? { page: clean ? 'cleaning' : 'scanning' } : clean ? { page: 'result', run: ended.run ?? '' } : ended.kind === 'deep' ? { page: lastDeep?.duplicates ? 'duplicates' : 'storage' } : { page: 'found' })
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
  const alone = alonePages.includes(place.page)
  const shown = <Shown key={`${place.page}/${place.row ?? ''}/${place.run ?? ''}/${place.kind ?? ''}`} place={place} />
  return (
    // The handler only adds arrow keys to links that work without it.
    // oxlint-disable-next-line jsx-a11y/no-static-element-interactions
    <div className="frame" onKeyDown={arrows}>
      <section className="notices" aria-label={t('notices')}>
        {overview && overview.mode !== 'real' && <p className="practice"><Rich text={t(overview.mode)} /></p>}
        {overview?.administrator && <Note kind="warn"><Rich text={t('administrator')} /></Note>}
        {overview?.damaged && <Note kind="warn"><Rich text={t('damaged')} /></Note>}
        {failed && <Note kind="err" action={<Button onClick={() => set({ problem: null })}>{t('close')}</Button>}><b>{failed.title}.</b> {failed.text}</Note>}
        {overview?.recovery && !alone && <Note kind="warn" action={<Button onClick={() => go({ page: 'recovery' })}>{t('interrupted.act')}</Button>}><Rich text={t('interrupted')} /></Note>}
        {overview && overview.leftovers > 0 && <Leftovers count={overview.leftovers} />}
        <Ended />
      </section>
      <AskClose />
      {alone ? shown : (
        <div className="body">
          <nav className="side" data-arrows aria-label={t('nav')}>
            {entries.map((n) => {
              const name = n.name || t('trash')
              return (
                <a key={n.page} href={`#${n.page}`} title={name} className={n.page === 'settings' ? 'end' : undefined} aria-current={n.pages.includes(place.page) ? 'page' : undefined} onClick={(e) => { e.preventDefault(); go({ page: n.page }) }}>
                  <Icon as={n.icon} /><span>{name}</span>
                </a>
              )
            })}
            <JobLine />
          </nav>
          {overview || problem ? shown : <main className="main"><Loading title={t('dashboard.loading')} /></main>}
        </div>
      )}
    </div>
  )
}
