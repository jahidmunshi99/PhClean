import { ChevronLeft, Copy as CopyIcon, FolderOpen, Image as Picture } from 'lucide-react'
import { useCallback, useEffect, useState } from 'react'
import { back, go, preview } from '../actions'
import { call, failure } from '../engine/call'
import type { Copies, CopyGroup, Duplicates as Found, Failure, FilePreview } from '../engine/types'
import { day, honest, number, size, when } from '../format'
import { Button, Empty, Head, Icon, Loading, Note, Page, ProblemNote, Select, Table, whyText } from '../parts/basics'
import { Ledger } from '../parts/Ledger'
import { Say } from '../parts/Say'
import { get, set, useApp } from '../state'
import { t } from '../text'
import { kindOptions } from '../text/names'
import { stopReason } from './Clean'
import { homeDrive } from './Dashboard'

const PART = 100
const total = (picked: ReadonlyMap<number, number>) => [...picked.values()].reduce((a, b) => a + b, 0)

function Bar({ children }: { children?: React.ReactNode }) {
  const app = useApp()
  const stop = stopReason(app)
  const text = t('clean.selected', { size: size(total(app.copies)) })
  return (
    <>
      <div className="say"><p><b>{text}</b></p><p className="sub small">{stop ?? t('copies.selected', { count: app.copies.size })}</p></div>
      <Say text={text} />
      {children}
      <Button look="primary" id="preview" disabled={app.copies.size === 0 || stop !== null} onClick={() => preview('duplicates')}>{t('clean.preview')}</Button>
    </>
  )
}

const search = <Button look="primary" onClick={() => go({ page: 'deep' })}>{t('copies.search')}</Button>

/** The list keeps its order and filter while the user looks at single groups. */
let order = 'size'
let filter = ''

export function Duplicates() {
  const app = useApp()
  const scan = app.overview?.deep ?? null
  const [sort, setSort] = useState(order)
  const [kind, setKind] = useState(filter)
  const [found, setFound] = useState<Found | null>(null)
  const [problem, setProblem] = useState<Failure | null>(null)
  const [saved, setSaved] = useState(false)
  const load = useCallback(
    (offset: number, limit: number) => call('get_duplicates', { scan: scan ?? 0, sort, kind, offset, limit }),
    [scan, sort, kind],
  )
  useEffect(() => {
    order = sort
    filter = kind
    let mine = true
    if (scan !== null) load(0, PART).then((f) => mine && setFound(f), (e: unknown) => mine && setProblem(failure(e)))
    return () => {
      mine = false
    }
  }, [scan, load, sort, kind])

  const more = async () => {
    if (!found) return
    const next = await load(found.groups.length, PART)
    setFound({ ...next, groups: [...found.groups, ...next.groups] })
  }
  /** All but the suggested copy of each group. Groups where the user chose another copy to keep stay as they are. */
  const all = async () => {
    const copies = new Map(get().copies)
    for (let at = 0; ; at += 500) {
      const part = await load(at, 500)
      for (const g of part.groups) if (!get().keep.has(g.id)) for (const id of g.removable) copies.set(id, g.size)
      if (at + 500 >= part.total) break
    }
    set({ copies })
  }
  const report = async () => {
    try {
      setSaved(await call('save_report', { what: 'duplicates', format: 'csv', hide: true }))
    } catch (e) {
      setProblem(failure(e))
    }
  }

  if (scan === null || problem?.code === 'NOT_SEARCHED') {
    return <Page head={<Head title={t('nav.duplicates')} />}><Empty icon={CopyIcon} title={t('copies.empty')} text={t('copies.empty.text')}>{search}</Empty></Page>
  }
  if (!found) return <Page head={<Head title={t('nav.duplicates')} />}>{problem ? <ProblemNote problem={problem} /> : <Loading title={t('files.loading')} />}</Page>
  if (found.total === 0 && !kind) {
    return <Page head={<Head title={t('nav.duplicates')} />}><Empty icon={CopyIcon} title={t('copies.none')} text={t('copies.none.text')}>{search}</Empty></Page>
  }
  const here = (g: Copies) => g.removable.filter((id) => app.copies.has(id)).length
  const chosen = total(app.copies)
  return (
    <Page
      head={
        <>
          <Head title={t('copies.title', { size: size(found.bytes) })} text={t('copies.text', { count: found.total, when: when(found.finished_at) })}>
            <Button onClick={() => go({ page: 'deep' })}>{t('scanning.again')}</Button>
          </Head>
          <Ledger drive={homeDrive(app)} label={t('ledger.selected')} parts={[{ name: 'chosen', bytes: chosen, on: true }, { name: 'rest', bytes: Math.max(0, found.bytes - chosen), on: false }].filter((p) => p.bytes > 0)} />
        </>
      }
      bar={<Bar />}
    >
      {problem && <ProblemNote problem={problem} />}
      <div className="tools">
        <Select label={t('sort')} value={sort} onChange={setSort} options={[['size', t('sort.gain')], ['name', t('sort.name')], ['copies', t('sort.copies')]]} />
        <Select label={t('kind')} value={kind} onChange={setKind} options={kindOptions()} />
        <Button onClick={() => void all()}>{t('copies.all')}</Button>
        {app.copies.size > 0 && <Button look="quiet" onClick={() => set({ copies: new Map() })}>{t('copies.clear')}</Button>}
      </div>
      <Table name={t('nav.duplicates')} columns={[{ text: t('files.name') }, { text: t('copies.copies'), look: 'num' }, { text: t('copies.each'), look: 'num opt' }, { text: t('copies.gain'), look: 'num' }, { text: t('copies.chosen') }, { text: <span className="vh">{t('dashboard.action')}</span>, look: 'num' }]}>
        {found.groups.map((g) => (
          <tr key={g.id}>
            <th scope="row">{honest(g.name)}<span className="path">{t(`kind.${g.kind}` as 'kind.other')}</span></th>
            <td className="num">{number(g.copies)}</td>
            <td className="num opt">{size(g.size)}</td>
            <td className="num"><b>{size(g.bytes)}</b></td>
            <td>{here(g) ? t('copies.some', { some: here(g), all: g.copies }) : t('copies.nothing')}</td>
            <td className="num"><Button look="quiet" id={`group-${g.id}`} name={`${t('copies.compare')} ${honest(g.name)}`} onClick={() => go({ page: 'copies', row: g.id })}>{t('copies.compare')}</Button></td>
          </tr>
        ))}
      </Table>
      {found.groups.length < found.total && <div className="btns gap"><Button onClick={() => void more()}>{t('copies.more', { some: number(found.groups.length), all: number(found.total) })}</Button></div>}
      {found.cloud_only > 0 && <p className="sub gap">{t('copies.cloud', { count: found.cloud_only })}</p>}
      {found.changed > 0 && <p className="sub gap">{t('copies.changed', { count: found.changed })}</p>}
      <div className="btns gap"><Button look="quiet" onClick={() => void report()}>{t('report.save')}</Button></div>
      <p role="status" className="sub">{saved && t('report.saved')}</p>
    </Page>
  )
}

/** The picture is drawn from bytes that the engine read. The interface never gets the file. */
export function PreviewOf({ scan, item, name }: { scan: number; item: number; name: string }) {
  const [shown, setShown] = useState<FilePreview | 'failed' | null>(null)
  const [url, setUrl] = useState<string | null>(null)
  useEffect(() => {
    let mine = true
    let made: string | null = null
    call('get_preview', { scan, item }).then(
      (p) => {
        if (!mine) return
        if (p.kind === 'picture') {
          made = URL.createObjectURL(new Blob([Uint8Array.from(atob(p.data), (c) => c.charCodeAt(0))], { type: p.media }))
          setUrl(made)
        }
        setShown(p)
      },
      () => mine && setShown('failed'),
    )
    return () => {
      mine = false
      if (made) URL.revokeObjectURL(made)
    }
  }, [scan, item])
  if (shown === null) return <p className="pic sub">{t('show.loading')}</p>
  if (shown === 'failed') return <p className="pic sub">{t('show.failed')}</p>
  if (shown.kind === 'text') return <pre className="pic" tabIndex={0} role="region" aria-label={t('show.of', { name })}>{honest(shown.text.replaceAll('\t', '  ').replaceAll('\r', '')).replaceAll('[U+000A]', '\n')}{shown.cut && '\n…'}</pre>
  if (shown.kind === 'picture' && url) return <img className="pic" src={url} alt={t('show.of', { name })} onError={() => setShown('failed')} />
  return <p className="pic sub"><Icon as={Picture} />{t('show.none')}</p>
}

const groups = () => back({ page: 'duplicates' })

export function Compare({ id }: { id: number }) {
  const app = useApp()
  const scan = app.overview?.deep ?? 0
  const [group, setGroup] = useState<CopyGroup | null>(null)
  const [problem, setProblem] = useState<Failure | null>(null)
  useEffect(() => {
    call('get_copies', { scan, group: id }).then(setGroup, (e: unknown) => setProblem(failure(e)))
  }, [scan, id])
  const top = <button type="button" className="text field up" onClick={groups}><Icon as={ChevronLeft} />{t('copies.groups')}</button>
  if (problem || !group) return <Page head={<>{top}<Head title={t('copies.compare')} /></>}>{problem ? <ProblemNote problem={problem} /> : <Loading title={t('files.loading')} />}</Page>
  const name = honest(group.copies[0]?.file.name ?? '')
  const kept = app.keep.get(id) ?? group.copies[0]?.file.id
  const mine = group.copies.filter((c) => app.copies.has(c.file.id)).length
  const keep = (item: number) => {
    const copies = new Map(app.copies)
    copies.delete(item)
    const other = new Map(app.keep)
    if (item === group.copies[0]?.file.id) other.delete(id)
    else other.set(id, item)
    set({ keep: other, copies })
  }
  const remove = (item: number, yes: boolean) => {
    const copies = new Map(app.copies)
    if (yes) copies.set(item, group.size)
    else copies.delete(item)
    set({ copies })
  }
  const show = (item: number) => call('show_in_folder', { scan, item }).catch((e: unknown) => setProblem(failure(e)))
  return (
    <Page
      head={<>{top}<Head title={t('copies.same', { name, count: group.copies.length })} text={t('copies.checked')} /></>}
      bar={<><div className="say"><p><b>{t('copies.here', { count: mine })}</b></p><p className="sub small">{t('copies.stays', { size: size(mine * group.size) })}</p></div><Button onClick={groups}>{t('copies.groups')}</Button><Button look="primary" disabled={app.copies.size === 0 || stopReason(app) !== null} onClick={() => preview('duplicates')}>{t('clean.preview')}</Button></>}
    >
      <div className="copies" role="radiogroup" aria-label={t('copies.keep')}>
        {group.copies.map(({ file, names }, n) => {
          const stays = file.id === kept
          const cannot = names > 1 ? t('copies.names', { count: names }) : file.why ? `${whyText(file.why)}.` : null
          return (
            <article key={file.id} className={stays ? 'copy keep' : 'copy'} aria-label={`${honest(file.name)}, ${honest(file.folder)}`}>
              <PreviewOf scan={scan} item={file.id} name={honest(file.name)} />
              <div className="in">
                <label className="field"><input type="radio" name="keep" checked={stays} onChange={() => keep(file.id)} /><b>{t('copies.keep.this')}</b></label>
                <dl className="facts small">
                  <dt>{t('files.name')}</dt><dd>{honest(file.name)}</dd>
                  <dt>{t('copies.folder')}</dt><dd>{honest(file.folder)}</dd>
                  <dt>{t('files.used')}</dt><dd>{day(file.modified)}</dd>
                  <dt>{t('files.size')}</dt><dd>{size(file.bytes)}</dd>
                </dl>
                <p className="sub small">{cannot ?? (n === 0 ? t(`copies.why.${group.why}` as 'copies.why.older') : '')}</p>
                <div className="end">
                  <label className="field">
                    <input type="checkbox" checked={app.copies.has(file.id)} disabled={stays || cannot !== null} onChange={(e) => remove(file.id, e.target.checked)} />
                    {t(stays || cannot ? 'copies.this.stays' : 'copies.remove')}
                  </label>
                  <Button onClick={() => void show(file.id)} name={`${t('show.folder')}: ${honest(file.folder)}`}><Icon as={FolderOpen} />{t('show.folder')}</Button>
                </div>
              </div>
            </article>
          )
        })}
      </div>
      {group.copies.length < 2 && <Note>{t('copies.one-left')}</Note>}
    </Page>
  )
}
