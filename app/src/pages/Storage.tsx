import { hierarchy, treemap, treemapSquarify } from 'd3-hierarchy'
import { ChartBarStacked, ChevronRight, Eye, File, FolderOpen, Folder as FolderIcon } from 'lucide-react'
import { type KeyboardEvent, type ReactNode, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { choose, go, preview } from '../actions'
import { call, failure } from '../engine/call'
import type { Area, Failure, FileLine, FolderView, Storage as Measured } from '../engine/types'
import { day, honest, number, size, when } from '../format'
import { Button, Empty, Head, Icon, Loading, Page, ProblemNote, Select, Table, whyText } from '../parts/basics'
import { FileList } from '../parts/FileList'
import { Say } from '../parts/Say'
import { Sheet } from '../parts/Sheet'
import { set, useApp } from '../state'
import { t } from '../text'
import { kindOptions } from '../text/names'
import { Tabs } from '../parts/Tabs'
import { stopReason } from './Clean'
import { PreviewOf } from './Duplicates'

const tabs = (at: 'storage' | 'map' | 'large') => <Tabs name={t('nav.storage')} at={at} pages={[['storage', t('storage.overview')], ['map', t('storage.map')], ['large', t('storage.large')]]} />

function NotMeasured({ at }: { at: 'storage' | 'map' | 'large' }) {
  return (
    <Page head={<><Head title={t('nav.storage')} />{tabs(at)}</>}>
      <Empty icon={ChartBarStacked} title={t('storage.empty')} text={t('storage.empty.text')}><Button look="primary" onClick={() => go({ page: 'deep' })}>{t('job.deep')}</Button></Empty>
    </Page>
  )
}

export function Storage() {
  const scan = useApp().overview?.deep ?? null
  const [all, setAll] = useState<Measured | null>(null)
  const [problem, setProblem] = useState<Failure | null>(null)
  const [saved, setSaved] = useState(false)
  useEffect(() => {
    if (scan !== null) call('get_storage', { scan }).then(setAll, (e: unknown) => setProblem(failure(e)))
  }, [scan])
  if (scan === null) return <NotMeasured at="storage" />
  if (!all) return <Page head={<><Head title={t('nav.storage')} />{tabs('storage')}</>}>{problem ? <ProblemNote problem={problem} /> : <Loading title={t('scanning.adding')} />}</Page>
  const most = Math.max(...all.kinds.map((k) => k.bytes), 1)
  const report = () => call('save_report', { what: 'storage', format: 'csv', hide: true }).then(setSaved, (e: unknown) => setProblem(failure(e)))
  return (
    <Page
      head={
        <>
          <Head title={t('nav.storage')} text={t('storage.text', { size: size(all.bytes), files: t('files', { count: all.files }), when: when(all.finished_at) })}>
            <Button onClick={() => void report()}>{t('report.save')}</Button>
            <Button onClick={() => go({ page: 'deep' })}>{t('storage.again')}</Button>
          </Head>
          {tabs('storage')}
        </>
      }
    >
      {problem && <ProblemNote problem={problem} />}
      <p role="status" className="sub">{saved && t('report.saved')}</p>
      <div className="cols">
        <section>
          <h2>{t('storage.kinds')}</h2>
          <ul>
            {all.kinds.map((k) => (
              <li key={k.kind} className="hb">
                <button type="button" className="text" data-key={k.kind} onClick={() => go({ page: 'large', kind: k.kind })}>{t(`kind.${k.kind}` as 'kind.other')}</button>
                <span className="tr" aria-hidden="true"><i style={{ width: `${Math.max(1, (k.bytes / most) * 100)}%` }} /></span>
                <b className="num">{size(k.bytes)}</b>
              </li>
            ))}
          </ul>
          {all.unknown > all.too_deep && <p className="sub small">{t('storage.unknown', { count: all.unknown - all.too_deep })}</p>}
          {all.too_deep > 0 && <p className="sub small">{t('storage.deep', { count: all.too_deep })}</p>}
        </section>
        <section>
          <h2>{t('storage.folders')}</h2>
          <Table name={t('storage.folders')} columns={[{ text: t('copies.folder') }, { text: t('files.size'), look: 'num' }]}>
            {all.folders.map((f) => (
              <tr key={f.id}><th scope="row"><button type="button" className="text wrap-any" data-key={`f${f.id}`} onClick={() => go({ page: 'map', row: f.id })}>{honest(inside(all.places, f.path))}</button></th><td className="num"><b>{size(f.bytes)}</b></td></tr>
            ))}
          </Table>
        </section>
      </div>
    </Page>
  )
}

/** With one measured place, its own path in front of every folder says nothing new. */
export function inside(places: string[], path: string): string {
  const start = places.length === 1 ? places[0] : undefined
  return start && path.startsWith(start) && path.length > start.length + 1 ? path.slice(start.length).replace(/^[/\\]/, '') : path
}

type Box = { area: Area | null; x: number; y: number; w: number; h: number }

function layout(view: FolderView, width: number, height: number): Box[] {
  type Node = { area: Area | null; bytes: number; children?: Node[] }
  const children: Node[] = view.areas.map((area) => ({ area, bytes: area.bytes }))
  if (view.other_bytes > 0) children.push({ area: null, bytes: view.other_bytes })
  const root = hierarchy<Node>({ area: null, bytes: 0, children }, (n) => n.children).sum((n) => n.bytes)
  const map = treemap<Node>().size([width, height]).tile(treemapSquarify)(root)
  return (map.children ?? []).map((n) => ({ area: n.data.area, x: n.x0, y: n.y0, w: n.x1 - n.x0, h: n.y1 - n.y0 })).filter((b) => b.w >= 1 && b.h >= 1)
}

/** The nearest box in one direction, seen from the middle of the box `from`. */
export function next(boxes: Box[], from: number, key: string): number {
  const at = boxes[from]
  if (!at) return 0
  const middle = (b: Box) => [b.x + b.w / 2, b.y + b.h / 2] as const
  const [x, y] = middle(at)
  let best = from
  let least = Infinity
  boxes.forEach((b, n) => {
    const [bx, by] = middle(b)
    const [right, down] = [bx - x, by - y]
    const along = { ArrowRight: right, ArrowLeft: -right, ArrowDown: down, ArrowUp: -down }[key] ?? 0
    const across = key === 'ArrowRight' || key === 'ArrowLeft' ? down : right
    const far = along + Math.abs(across) * 2
    if (n !== from && along > 0.5 && far < least) [best, least] = [n, far]
  })
  return best
}

const areaName = (a: Area | null, view: FolderView) =>
  a ? t(a.folder ? 'map.folder' : 'map.file', { name: honest(a.name), size: size(a.bytes) }) + (a.partly ? `, ${t('map.partly')}` : '') : t('map.other', { count: view.other_items, size: size(view.other_bytes) })

function AreaMap({ view, at, setAt, open }: { view: FolderView; at: number; setAt: (id: number) => void; open: (a: Area) => void }) {
  const box = useRef<HTMLDivElement>(null)
  const [room, setRoom] = useState({ w: 0, h: 0 })
  useLayoutEffect(() => {
    const el = box.current
    if (!el) return
    const watch = new ResizeObserver(() => setRoom({ w: el.clientWidth, h: el.clientHeight }))
    watch.observe(el)
    return () => watch.disconnect()
  }, [])
  const boxes = useMemo(() => layout(view, room.w, room.h), [view, room])
  const focused = Math.max(0, boxes.findIndex((b) => b.area?.id === at))
  const keys = (e: KeyboardEvent, area: Area | null) => {
    if (e.key === 'Enter' && area?.folder) {
      e.preventDefault()
      open(area)
    }
    if (!e.key.startsWith('Arrow')) return
    e.preventDefault()
    const to = next(boxes, focused, e.key)
    const reached = boxes[to]?.area
    if (reached) setAt(reached.id)
    box.current?.querySelectorAll('button')[to]?.focus()
  }
  return (
    <div className="map" role="group" aria-label={t('map.of', { name: honest(view.steps.at(-1)?.name ?? t('nav.storage')), count: view.areas.length })} ref={box}>
      {boxes.map((b, n) => (
        <button
          key={b.area?.id ?? 'other'}
          type="button"
          tabIndex={n === focused ? 0 : -1}
          className={`${b.area?.folder ? 'd' : ''}${b.area?.partly ? ' x' : ''}${b.area?.id === at ? ' at' : ''}`}
          aria-pressed={b.area?.id === at}
          title={areaName(b.area, view)}
          style={{ left: b.x, top: b.y, width: b.w, height: b.h }}
          onClick={() => b.area && setAt(b.area.id)}
          onDoubleClick={() => b.area?.folder && open(b.area)}
          onKeyDown={(e) => keys(e, b.area)}
        >
          <span className="vh">{areaName(b.area, view)}</span>
          {b.w > 60 && b.h > 24 && <span aria-hidden="true"><b>{b.area ? honest(b.area.name) : t('map.rest')}</b>{b.h > 44 && size(b.area?.bytes ?? view.other_bytes)}</span>}
        </button>
      ))}
    </div>
  )
}

/** The choice between map and table stays until PhClean is closed. */
let asTable = false

export function StorageMap({ start }: { start?: number }) {
  const scan = useApp().overview?.deep ?? null
  const [folder, setFolder] = useState<number | null>(start ?? null)
  const [view, setView] = useState<FolderView | null>(null)
  const [at, setAt] = useState(-1)
  const [table, setTable] = useState(asTable)
  const [problem, setProblem] = useState<Failure | null>(null)
  const heading = useRef<HTMLElement>(null)
  const moved = useRef<'asked' | 'arrived' | null>(null)
  useEffect(() => {
    if (scan === null) return
    let mine = true
    call('get_folder', { scan, folder }).then((v) => {
      if (!mine) return
      if (moved.current) moved.current = 'arrived'
      setView(v)
      setAt(v.areas[0]?.id ?? -1)
    }, (e: unknown) => setProblem(failure(e)))
    return () => {
      mine = false
    }
  }, [scan, folder])
  const enter = (id: number | null) => {
    moved.current = 'asked'
    setFolder(id)
  }
  // The area that had the focus is gone. The path takes it, so that Backspace works at once.
  useEffect(() => {
    if (moved.current !== 'arrived') return
    moved.current = null
    heading.current?.focus()
  })
  const up = () => {
    const parent = view?.steps.at(-2)
    if (parent) enter(parent.id)
    else if (view && view.id !== null && (folder !== null)) enter(null)
  }
  const show = (yes: boolean) => {
    asTable = yes
    setTable(yes)
  }
  if (scan === null) return <NotMeasured at="map" />
  const chosen = view?.areas.find((a) => a.id === at)
  const views = (
    <div className="btns" role="group" aria-label={t('map.view')}>
      <button type="button" className="btn" aria-pressed={!table} onClick={() => show(false)}>{t('storage.map')}</button>
      <button type="button" className="btn" aria-pressed={table} onClick={() => show(true)}>{t('map.table')}</button>
    </div>
  )
  return (
    <Page
      head={<><Head title={t('nav.storage')} text={t('map.text')}>{views}</Head>{tabs('map')}</>}
      bar={chosen && (
        <>
          <div className="say"><p><b>{honest(chosen.name)}</b></p><p className="sub small">{chosen.folder ? t('map.about', { size: size(chosen.bytes), files: t('files', { count: chosen.files }), day: day(chosen.modified) }) : t('map.about.file', { size: size(chosen.bytes), day: day(chosen.modified) })}</p></div>
          <Button onClick={() => void call('show_in_folder', { scan, item: chosen.id }).catch((e: unknown) => setProblem(failure(e)))}>{t('show.folder')}</Button>
          <Button look="primary" disabled={!chosen.folder} onClick={() => enter(chosen.id)}>{t('map.open')}</Button>
        </>
      )}
    >
      {problem && <ProblemNote problem={problem} />}
      {!view ? <Loading title={t('files.loading')} /> : (
        // The key only repeats the links of the path above the map.
        // oxlint-disable-next-line jsx-a11y/no-static-element-interactions
        <div className="mapped" onKeyDown={(e) => { if (e.key === 'Backspace') { e.preventDefault(); up() } }}>
          <div className="field apart">
            <nav aria-label={t('map.path')}>
              <ol className="crumbs">
                {view.steps.map((s, n) => (
                  <li key={s.id}>{n > 0 && <Icon as={ChevronRight} />}{n === view.steps.length - 1 ? <b aria-current="location" tabIndex={-1} ref={heading}>{honest(s.name)}</b> : <button type="button" className="text" onClick={() => enter(s.id)}>{honest(s.name)}</button>}</li>
                ))}
              </ol>
            </nav>
            <b role="status">{size(view.bytes)}</b>
          </div>
          {view.areas.length === 0 && view.other_items === 0 && <Empty icon={FolderIcon} title={t('map.empty')} text={t('map.empty.text')}><Button look="primary" onClick={up}>{t('map.up')}</Button></Empty>}
          {table ? (
            <Table name={t('storage.map')} columns={[{ text: t('files.name') }, { text: t('map.part'), look: 'num' }, { text: t('files.size'), look: 'num' }]}>
              {view.areas.slice(0, 500).map((a) => (
                <tr key={a.id} aria-current={a.id === at ? 'true' : undefined}>
                  <th scope="row">{a.folder ? <button type="button" className="text" onClick={() => enter(a.id)}>{honest(a.name)}</button> : honest(a.name)}</th>
                  <td className="num">{view.bytes ? `${Math.round((a.bytes / view.bytes) * 100)}%` : ''}</td>
                  <td className="num"><b>{a.partly ? t('map.at-least', { size: size(a.bytes) }) : size(a.bytes)}</b></td>
                </tr>
              ))}
              {(view.other_items > 0 || view.areas.length > 500) && <tr><th scope="row">{t('map.rest')}</th><td className="num">{number(view.other_items + Math.max(0, view.areas.length - 500))}</td><td className="num"><b>{size(view.other_bytes + view.areas.slice(500).reduce((n, a) => n + a.bytes, 0))}</b></td></tr>}
            </Table>
          ) : (
            <>
              <AreaMap view={view} at={at} setAt={setAt} open={(a) => enter(a.id)} />
              <ul className="keys" aria-hidden="true"><li><span className="sw" style={{ background: 'var(--map2)' }} />{t('map.key.folder')}</li><li><span className="sw" style={{ background: 'var(--map1)' }} />{t('map.key.file')}</li><li><span className="sw x" />{t('map.partly')}</li></ul>
            </>
          )}
        </div>
      )}
    </Page>
  )
}

const MB = 1000 * 1000
const sizes: [string, string][] = [[String(1000 * MB), '1 GB'], [String(500 * MB), '500 MB'], [String(100 * MB), '100 MB'], [String(10 * MB), '10 MB']]

export function Large({ kind: first = '' }: { kind?: string }) {
  const app = useApp()
  const scan = app.overview?.deep ?? null
  const [kind, setKind] = useState(first)
  const [sort, setSort] = useState('size')
  const [seen, setSeen] = useState<FileLine | null>(null)
  const [problem, setProblem] = useState<Failure | null>(null)
  const min = app.settings.large_file_size ?? String(100 * MB)
  const load = useCallback((search: string, offset: number, limit: number) => call('get_largest', { scan: scan ?? 0, min_size: Number(min), kind, search, sort, offset, limit }), [scan, min, kind, sort])
  if (scan === null) return <NotMeasured at="large" />
  const bytes = [...app.large.values()].reduce((a, b) => a + b, 0)
  const text = t('clean.selected', { size: size(bytes) })
  const stop = stopReason(app)
  const tick = (l: FileLine, on: boolean) => {
    const large = new Map(app.large)
    if (on) large.set(l.id, l.bytes)
    else large.delete(l.id)
    set({ large })
  }
  const smaller = sizes[sizes.findIndex(([least]) => least === min) + 1]
  const act = (l: FileLine): ReactNode => (
    <>
      <button type="button" className="icon" aria-label={t('show.preview', { name: honest(l.name) })} title={t('show.preview.short')} onClick={() => setSeen(l)}><Icon as={Eye} /></button>
      <button type="button" className="icon" aria-label={t('show.in', { name: honest(l.name) })} title={t('show.folder')} onClick={() => void call('show_in_folder', { scan, item: l.id }).catch((e: unknown) => setProblem(failure(e)))}><Icon as={FolderOpen} /></button>
    </>
  )
  return (
    <Page
      head={<><Head title={t('nav.storage')} text={t('large.text')} />{tabs('large')}</>}
      bar={<><div className="say"><p><b>{text}</b></p><p className="sub small">{stop ?? t('large.selected', { count: app.large.size })}</p></div><Say text={text} /><Button look="primary" id="preview" disabled={app.large.size === 0 || stop !== null} onClick={() => preview('large_files')}>{t('clean.preview')}</Button></>}
    >
      {problem && <ProblemNote problem={problem} />}
      <FileList
        name={t('storage.large')}
        load={load}
        third={{ title: t('kind'), cell: (l) => (l.why ? whyText(l.why) : t(`kind.${l.category ?? 'other'}` as 'kind.other')) }}
        tick={{ on: (l) => app.large.has(l.id), set: tick, can: (l) => l.why === null, name: (l) => `${honest(l.name)}, ${size(l.bytes)}${l.why ? `, ${whyText(l.why)}` : ''}` }}
        act={act}
        empty={
          <Empty icon={File} title={t('large.none', { size: sizes.find(([least]) => least === min)?.[1] ?? '' })} text={t(smaller ? 'large.none.text' : 'files.none.type')}>
            {smaller && <Button onClick={() => void choose('large_file_size', smaller[0])}>{t('large.smaller', { size: smaller[1] })}</Button>}
          </Empty>
        }
        tools={
          <>
            <Select label={t('large.min')} value={min} options={sizes} onChange={(v) => void choose('large_file_size', v)} />
            <Select label={t('kind')} value={kind} options={kindOptions()} onChange={setKind} />
            <Select label={t('sort')} value={sort} options={[['size', t('files.size')], ['name', t('sort.name')], ['modified', t('sort.oldest')]]} onChange={setSort} />
          </>
        }
      />
      {seen && <Sheet title={honest(seen.name)} onClose={() => setSeen(null)}><PreviewOf scan={scan} item={seen.id} name={honest(seen.name)} /></Sheet>}
    </Page>
  )
}
