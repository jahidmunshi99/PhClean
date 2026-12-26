import { ChevronRight, CircleCheck } from 'lucide-react'
import { useCallback, useEffect, useRef } from 'react'
import { back, chosen, go, leaveOut, pick, preview } from '../actions'
import { call } from '../engine/call'
import type { Row } from '../engine/types'
import { number, size } from '../format'
import { Button, Empty, Head, Icon, Mark, Page, kindOf, whyText } from '../parts/basics'
import { FileList } from '../parts/FileList'
import { Ledger } from '../parts/Ledger'
import { Say } from '../parts/Say'
import { type State, isBusy, useApp } from '../state'
import { t } from '../text'
import { homeDrive } from './Dashboard'

const isCache = (r: Row) => r.category.endsWith('-cache')
const canPick = (r: Row) => !r.locked && (r.class === 'safe' || r.class === 'review')

export const ledgerParts = (rows: Row[]) =>
  rows.filter(canPick).map((r) => {
    const bytes = chosen(r).bytes
    return { name: r.name, bytes: bytes || r.bytes, on: bytes > 0 }
  })

export function selected(app: State) {
  const all = (app.found?.rows ?? []).map(chosen)
  return { files: all.reduce((n, c) => n + c.files, 0), bytes: all.reduce((n, c) => n + c.bytes, 0) }
}

/** Why cleaning is not possible now, or nothing. */
export function stopReason(app: State): string | null {
  if (app.overview?.administrator) return t('clean.administrator')
  if (app.overview?.leftovers) return t('clean.leftovers')
  if (app.overview?.recovery) return t('clean.recovery')
  if (isBusy(app.job)) return t('clean.busy')
  return null
}

export function CleanBar() {
  const app = useApp()
  const { files, bytes } = selected(app)
  const stop = stopReason(app)
  const total = t('clean.selected', { size: size(bytes) })
  return (
    <>
      <div className="say">
        <p><b>{total}</b></p>
        <p className="sub small">{stop ?? t('clean.selected.text', { files: t('files', { count: files }) })}</p>
      </div>
      <Say text={total} />
      <Button look="primary" id="preview" disabled={files === 0 || stop !== null} onClick={() => preview('rules')}>{t('clean.preview')}</Button>
    </>
  )
}

function Line({ row }: { row: Row }) {
  const { picked } = useApp()
  const can = canPick(row)
  const mine = chosen(row)
  const part = can && picked.has(row.id) && mine.files < row.files
  const box = useRef<HTMLInputElement>(null)
  useEffect(() => {
    if (box.current) box.current.indeterminate = part
  }, [part])
  const kind = kindOf(row)
  const about = row.locked ? (row.locked.name ? t('clean.running', { name: row.locked.name }) : `${whyText(row.locked)}.`) : `${row.reason} ${row.effect}`
  return (
    <li className="row">
      <input
        ref={box}
        type="checkbox"
        aria-label={t('clean.row', { name: row.name, size: size(row.bytes), class: t(`class.${kind}`) })}
        aria-describedby={`row-${row.id}`}
        checked={picked.has(row.id)}
        disabled={!can}
        onChange={(e) => pick([row.id], e.target.checked)}
      />
      <div className="name">
        <b>{row.name}</b>
        <span id={`row-${row.id}`}>{about}{row.recent > 0 && ` ${t('clean.recent', { files: t('files', { count: row.recent }) })}`}</span>
      </div>
      <Mark kind={kind} />
      <span className="num files sub">{t('files', { count: part ? mine.files : row.files })}</span>
      <span className="num size">{size(part ? mine.bytes : row.bytes)}</span>
      <button type="button" className="icon" data-key={`row-${row.id}`} aria-label={t('clean.show', { name: row.name })} onClick={() => go({ page: 'files', row: row.id })}>
        <Icon as={ChevronRight} />
      </button>
    </li>
  )
}

function Lines({ title, rows, note }: { title: string; rows: Row[]; note?: string }) {
  const { picked } = useApp()
  const can = rows.filter(canPick)
  const on = can.filter((r) => picked.has(r.id)).length
  const box = useRef<HTMLInputElement>(null)
  const some = on > 0 && on < can.length
  useEffect(() => {
    if (box.current) box.current.indeterminate = some
  }, [some])
  if (rows.length === 0) return null
  // One tick never mixes items that are safe with items to check.
  const together = can.length > 1 && new Set(can.map((r) => r.class)).size === 1
  return (
    <section className="group">
      <div className="cap">
        {together && <input ref={box} type="checkbox" aria-label={t('clean.all', { name: title })} checked={on === can.length} onChange={(e) => pick(can.map((r) => r.id), e.target.checked)} />}
        <h2>{title}</h2>
        {note && <span className="sub small">{note}</span>}
        <span className="num">{size(rows.reduce((n, r) => n + r.bytes, 0))}</span>
      </div>
      <ul>{rows.map((r) => <Line key={r.id} row={r} />)}</ul>
    </section>
  )
}

export function Clean({ caches }: { caches: boolean }) {
  const app = useApp()
  const { found } = app
  const rows = found?.rows.filter((r) => isCache(r) === caches) ?? []
  const of = (category: string) => rows.filter((r) => r.category === category)
  const other = caches ? 'junk' : 'caches'
  const tab = (page: 'junk' | 'caches') => (
    <a href={`#${page}`} data-key={page} aria-current={(page === 'caches') === caches ? 'page' : undefined} onClick={(e) => { e.preventDefault(); go({ page }) }}>{t(`clean.${page}`)}</a>
  )
  return (
    <Page
      head={
        <>
          <Head title={t('clean')} text={t(caches ? 'clean.caches.text' : 'clean.junk.text')} />
          <nav className="tabs" data-arrows aria-label={t('clean.tabs')}>{tab('junk')}{tab('caches')}</nav>
          {found && <Ledger drive={homeDrive(app)} parts={ledgerParts(found.rows)} label={t('ledger.selected')} />}
        </>
      }
      bar={found && found.rows.length > 0 && <CleanBar />}
    >
      {!found && (
        <Empty icon={CircleCheck} title={t('clean.none')} text={t('clean.none.text')}><Button look="primary" onClick={() => go({ page: 'quick' })}>{t('job.quick')}</Button></Empty>
      )}
      {found && rows.length === 0 && (
        <Empty icon={CircleCheck} title={t(caches ? 'clean.empty.caches' : 'clean.empty.junk')} text={t('clean.empty.text')}>
          <Button look="primary" onClick={() => go({ page: other })}>{t(caches ? 'clean.empty.caches.act' : 'clean.empty.junk.act')}</Button>
        </Empty>
      )}
      {caches ? (
        <>
          <Lines title={t('clean.browsers')} rows={of('browser-cache')} />
          <Lines title={t('clean.apps')} rows={of('app-cache')} />
          <Lines title={t('clean.developer')} rows={of('developer-cache')} note={t('clean.never')} />
        </>
      ) : (
        <>
          <Lines title={t('clean.ready')} rows={rows.filter((r) => canPick(r) && r.class === 'safe')} />
          <Lines title={t('clean.check')} rows={rows.filter((r) => canPick(r) && r.class === 'review')} note={t('clean.never')} />
          <Lines title={t('clean.locked')} rows={rows.filter((r) => !canPick(r))} />
        </>
      )}
    </Page>
  )
}

/** The files of one row. Single files can be left out here. */
export function Files({ id }: { id: number }) {
  const { found, picked, without } = useApp()
  const scan = found?.scan
  const load = useCallback((_: string, offset: number, limit: number) => call('get_files', { scan: scan ?? 0, row: id, offset, limit }), [scan, id])
  const row = found?.rows.find((r) => r.id === id)
  if (!row) return <Page head={<Head title={t('clean')} />}><Empty icon={CircleCheck} title={t('clean.none')} text={t('clean.none.text')} /></Page>
  const on = picked.has(id)
  const out = without.get(id)
  const mine = on ? chosen(row) : row
  return (
    <Page
      head={<Head title={row.name} text={t(on ? 'files.text' : 'files.text.look', { files: t('files', { count: mine.files }), size: size(mine.bytes) })} />}
      bar={<><p className="say sub">{number(mine.files)} / {number(row.files)}</p><Button onClick={() => back({ page: isCache(row) ? 'caches' : 'junk' })}>{t('files.back')}</Button></>}
    >
      <FileList
        name={row.name}
        load={load}
        searchable={false}
        third={{ title: t('files.kind'), cell: () => <Mark kind={kindOf(row)} /> }}
        tick={{ on: (l) => on && !out?.has(l.id), can: () => on, set: (l, yes) => leaveOut(id, l, !yes) }}
      />
    </Page>
  )
}
