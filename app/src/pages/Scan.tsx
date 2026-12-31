import { Check, Circle, CircleCheck, CircleX, LoaderCircle, X } from 'lucide-react'
import { useState } from 'react'
import { back, cancel, go, pause, resume, startScan } from '../actions'
import { failure } from '../engine/call'
import type { Failure, Group } from '../engine/types'
import { number, size, when } from '../format'
import { kindOf, Button, Empty, Head, Icon, Loading, Mark, Note, Page, Progress, Rich, Table, problemText } from '../parts/basics'
import { Ledger } from '../parts/Ledger'
import { SaySometimes } from '../parts/Say'
import { isBusy, useApp } from '../state'
import { t } from '../text'
import { CleanBar, ledgerParts } from './Clean'
import { homeDrive, lasted } from './Dashboard'

const kinds: { group: Group; title: string; text: string; on: boolean }[] = [
  { group: 'temporary', title: t('quick.junk'), text: t('quick.junk.text'), on: true },
  { group: 'caches', title: t('quick.caches'), text: t('quick.caches.text'), on: true },
  { group: 'developer', title: t('quick.developer'), text: t('quick.developer.text'), on: false },
]

/** The choice stays until PhClean is closed, or until the setting for developer caches changes. */
let remembered: { groups: Group[]; developer: boolean } | null = null

export function Quick() {
  const { job, settings } = useApp()
  const developer = settings['rule.developer'] === 'on'
  const [groups, setGroups] = useState(remembered?.developer === developer ? remembered.groups : kinds.filter((k) => k.on || (k.group === 'developer' && developer)).map((k) => k.group))
  const [starting, setStarting] = useState(false)
  const [problem, setProblem] = useState<Failure | null>(null)
  const start = () => {
    setStarting(true)
    remembered = { groups, developer }
    startScan({ kind: 'quick', groups, places: [], duplicates: false }).catch((e: unknown) => {
      setProblem(failure(e))
      setStarting(false)
    })
  }
  const busy = isBusy(job)
  return (
    <Page
      head={<Head title={t('quick')} text={t('quick.text')} />}
      bar={
        <>
          <p className="say sub">{busy ? t('problem.BUSY.text') : groups.length ? t('quick.nothing') : t('quick.choose')}</p>
          <Button onClick={() => back({ page: 'dashboard' })}>{t('cancel')}</Button>
          <Button look="primary" onClick={start} disabled={busy || starting || groups.length === 0}>{starting ? t('quick.starting') : t('quick.start')}</Button>
        </>
      }
    >
      {problem && <Note kind="err"><b>{problemText(problem).title}.</b> {problemText(problem).text}</Note>}
      <div className="cols">
        <fieldset>
          <legend className="vh">{t('quick.what')}</legend>
          {kinds.map(({ group, title, text }) => (
            <label className="choice" key={group}>
              <input
                type="checkbox"
                aria-describedby={`about-${group}`}
                checked={groups.includes(group)}
                onChange={(e) => setGroups(e.target.checked ? [...groups, group] : groups.filter((g) => g !== group))}
              />
              <b>{title}</b>
              <span id={`about-${group}`}>{text}</span>
            </label>
          ))}
        </fieldset>
        <section>
          <h2>{t('quick.does')}</h2>
          <ul className="points">
            <li><Icon as={Check} />{t('quick.does.1')}</li>
            <li><Icon as={Check} />{t('quick.does.2')}</li>
            <li><Icon as={X} />{t('quick.not.1')}</li>
            <li><Icon as={X} />{t('quick.not.2')}</li>
          </ul>
        </section>
      </div>
    </Page>
  )
}

const partIcons = { waiting: Circle, running: LoaderCircle, done: CircleCheck }

export function Scanning() {
  const app = useApp()
  const { job } = app
  const again = <Button look="primary" onClick={() => go({ page: job?.kind === 'deep' ? 'deep' : 'quick' })}>{t('scanning.again')}</Button>
  if (!job || job.kind === 'clean' || (!isBusy(job) && job.state !== 'failed')) {
    return <Page head={<Head title={t('scanning')} />}><Empty icon={Circle} title={t('scanning.none')}>{again}</Empty></Page>
  }
  if (job.failure) {
    const p = problemText(job.failure)
    return <Page head={<Head title={t('scanning.failed')} />}><Empty icon={CircleX} title={p.title} text={p.text}>{again}</Empty></Page>
  }
  const done = job.parts.filter((p) => p.state === 'done').length
  const now = job.parts.find((p) => p.state === 'running')
  const paused = job.state === 'paused'
  const comparing = job.stage === 'duplicates'
  const step = paused ? t('scanning.paused') : comparing ? t('scanning.comparing') : now ? t('scanning.at', { name: now.name }) : done ? t('scanning.adding') : t('scanning.preparing')
  return (
    <Page
      head={
        <>
          <Head title={t('scanning')} text={t('scanning.text')} />
          <Ledger drive={homeDrive(app)} label={t('ledger.so-far')} part={job.bytes} />
        </>
      }
      bar={
        <>
          <p className="say sub">{t('scanning.stop.text')}</p>
          <Button onClick={() => void (paused ? resume() : pause())} disabled={job.state === 'stopping'}>{paused ? t('scanning.continue') : t('scanning.pause')}</Button>
          <Button onClick={() => void cancel()} disabled={job.state === 'stopping'}>{job.state === 'stopping' ? t('scanning.stopping') : t('scanning.stop')}</Button>
        </>
      }
    >
      <SaySometimes text={`${step}. ${t('scanning.parts', { done, all: job.parts.length })}`} />
      <div className="cols">
        <section>
          <div className="field apart">
            <h2>{step}</h2>
            <span className="sub">{t('scanning.parts', { done, all: job.parts.length })}</span>
          </div>
          <Progress label={t(`job.${job.kind}`)} value={done} max={job.parts.length} />
          <Table name={t('scanning.part')} columns={[{ text: t('scanning.part') }, { text: t('scanning.status') }]}>
            {job.parts.map((p) => (
              <tr key={p.name}><th scope="row">{p.name}</th><td><span className={p.state === 'done' ? 'mark safe' : 'mark lock'}><Icon as={partIcons[p.state]} />{t(`scanning.part.${p.state}`)}</span></td></tr>
            ))}
          </Table>
        </section>
        <section>
          <h2>{t('scanning.so-far')}</h2>
          <dl className="facts wide">
            <div><dt>{t('scanning.time')}</dt><dd>{lasted(job.seconds)}</dd></div>
            <div><dt>{t('scanning.files')}</dt><dd>{number(job.files)}</dd></div>
            <div><dt>{t('scanning.folders')}</dt><dd>{number(job.folders)}</dd></div>
          </dl>
        </section>
      </div>
    </Page>
  )
}

export function Found() {
  const app = useApp()
  const { found, overview } = app
  const again = <Button id="again" onClick={() => go({ page: 'quick' })}>{t('scanning.again')}</Button>
  if (!found) return <Page head={<Head title={t('job.quick')} />}><Loading title={t('scanning.adding')} /></Page>
  if (found.rows.length === 0) {
    return <Page head={<Head title={t('job.quick')} />}><Empty icon={CircleCheck} title={t('found.empty')} text={t('found.empty.text')}><Button look="primary" onClick={() => go({ page: 'dashboard' })}>{t('close')}</Button></Empty></Page>
  }
  const lines = (['safe', 'review', 'open', 'restricted'] as const)
    .map((kind) => {
      const rows = found.rows.filter((r) => kindOf(r) === kind)
      return { kind, rows, files: rows.reduce((n, r) => n + r.files, 0), bytes: rows.reduce((n, r) => n + r.bytes, 0) }
    })
    .filter((l) => l.rows.length > 0)
  const bytes = (kind: string) => lines.find((l) => l.kind === kind)?.bytes ?? 0
  const scanned = when(found.finished_at)
  const names = [...new Set(found.rows.flatMap((r) => r.locked?.name ?? []))].join(', ')
  const missing = overview?.last?.unknown_folders ?? found.missing
  return (
    <Page
      head={
        <>
          {bytes('safe') > 0 ? (
            <Head title={t('found.ready', { size: size(bytes('safe')) })} text={t('found.more', { size: size(bytes('review')), when: scanned })}>{again}</Head>
          ) : (
            <Head title={t('found.check', { size: size(bytes('review')) })} text={t('found.checked', { when: scanned })}>{again}</Head>
          )}
          <Ledger drive={homeDrive(app)} parts={ledgerParts(found.rows)} label={t('ledger.selected')} />
        </>
      }
      bar={<CleanBar />}
    >
      <Table
        name={t('job.quick')}
        columns={[{ text: t('found.result') }, { text: t('found.meaning'), look: 'opt' }, { text: t('found.files'), look: 'num' }, { text: t('found.size'), look: 'num' }, { text: <span className="vh">{t('dashboard.action')}</span>, look: 'num' }]}
      >
        {lines.map((l) => {
          const meaning = t(`found.${l.kind}`, { names })
          const junk = l.rows.some((r) => !r.category.endsWith('cache'))
          return (
            <tr key={l.kind}>
              <th scope="row"><Mark kind={l.kind} /><span className="path small-only">{meaning}</span></th>
              <td className="opt sub">{meaning}</td>
              <td className="num">{number(l.files)}</td>
              <td className="num"><b>{size(l.bytes)}</b></td>
              <td className="num"><Button look="quiet" id={l.kind} name={`${t('found.look')}: ${t(`class.${l.kind}`)}`} onClick={() => go({ page: junk ? 'junk' : 'caches' })}>{t('found.look')}</Button></td>
            </tr>
          )
        })}
      </Table>
      {missing > 0 && <div className="gap"><Note><Rich text={t('found.gaps', { count: missing })} /></Note></div>}
    </Page>
  )
}
