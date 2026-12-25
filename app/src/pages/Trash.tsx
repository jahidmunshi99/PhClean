import { Info, Trash2 } from 'lucide-react'
import { useEffect, useState } from 'react'
import { go, refresh } from '../actions'
import { call, failure } from '../engine/call'
import type { Failure, Restored, TrashLine, TrashList } from '../engine/types'
import { day, honest, size } from '../format'
import { Button, Empty, Head, Loading, Note, Page, ProblemNote, Table, whyText } from '../parts/basics'
import { Ledger } from '../parts/Ledger'
import { isBusy, useApp } from '../state'
import { t } from '../text'
import { homeDrive } from './Dashboard'

const MOST = 500

export function Trash() {
  const app = useApp()
  const [list, setList] = useState<TrashList | null>(null)
  const [picked, setPicked] = useState<ReadonlySet<number>>(new Set())
  const [problem, setProblem] = useState<Failure | null>(null)
  const [restored, setRestored] = useState<Restored | null>(null)
  const [said, setSaid] = useState('')
  const [waiting, setWaiting] = useState(false)
  const load = async () => {
    setList(await call('get_trash'))
    setPicked(new Set())
  }
  useEffect(() => {
    call('get_trash').then(setList, (e: unknown) => setProblem(failure(e)))
  }, [])
  const work = async (what: () => Promise<void>) => {
    setWaiting(true)
    setProblem(null)
    setRestored(null)
    setSaid('')
    try {
      await what()
      await load()
      await refresh()
    } catch (e) {
      setProblem(failure(e))
    }
    setWaiting(false)
  }
  const putBack = () => work(async () => setRestored(await call('restore_from_trash', { items: [...picked] })))
  const remove = () =>
    work(async () => {
      const result = await call('delete_from_trash', { items: [...picked] })
      if (result.agreed) setSaid(result.failed ? t('trash.failed', { count: result.failed }) : t('trash.deleted'))
    })

  if (!list) return <Page head={<Head title={t('trash')} />}>{problem ? <ProblemNote problem={problem} /> : <Loading title={t('trash.loading')} text={t('trash.loading.text')} />}</Page>
  if (list.lines.length === 0) {
    return (
      <Page head={<Head title={t('trash')} />}>
        <p role="status" className="sub">{said}</p>
        <Empty icon={Trash2} title={t('trash.empty')} text={t('trash.empty.text')}><Button onClick={() => go({ page: 'dashboard' })}>{t('trash.dashboard')}</Button></Empty>
      </Page>
    )
  }
  const chosen = list.lines.filter((l) => picked.has(l.id))
  const cleaning = chosen.some((l) => l.cleaning)
  const nowhere = chosen.some((l) => !l.cleaning && l.from === null)
  const busy = waiting || isBusy(app.job)
  const tick = (l: TrashLine, on: boolean) => {
    const now = new Set(picked)
    if (on) now.add(l.id)
    else now.delete(l.id)
    setPicked(now)
  }
  return (
    <Page
      head={<><Head title={t('trash.title', { size: size(list.bytes) })} text={t('trash.text', { count: list.lines.length })} /><Ledger drive={homeDrive(app)} label={t('ledger.trash')} part={list.bytes} /></>}
      bar={
        <>
          <p className="say sub">{cleaning ? t('trash.history') : nowhere ? t('trash.nowhere') : chosen.length ? t('trash.chosen', { count: chosen.length }) : t('trash.choose')}</p>
          <Button disabled={busy || chosen.length === 0 || cleaning || nowhere} onClick={() => void putBack()}>{t('history.ask.act')}</Button>
          <Button look="danger" disabled={busy} onClick={() => void remove()}>{chosen.length ? t('preview.delete') : t('trash.act')}</Button>
        </>
      }
    >
      {problem && <ProblemNote problem={problem} />}
      <div role="status">
        {said && <Note>{said}</Note>}
        {restored && <Note><b>{t('history.returned', { count: restored.returned })}</b>{restored.stayed.map((s) => <p key={s.why.code}>{t('files', { count: s.files })}: {whyText(s.why)}</p>)}</Note>}
      </div>
      <Table name={t('trash')} columns={[{ text: <span className="vh">{t('trash.select')}</span> }, { text: t('trash.item') }, { text: t('trash.when'), look: 'num opt' }, { text: t('files.size'), look: 'num' }]}>
        {list.lines.slice(0, MOST).map((l) => {
          const name = honest(l.name)
          return (
            <tr key={l.id}>
              <td className="tight"><input type="checkbox" aria-label={name} checked={picked.has(l.id)} onChange={(e) => tick(l, e.target.checked)} /></td>
              <th scope="row">{name}<span className="path">{l.cleaning ? t('trash.by') : l.from ? honest(l.from) : t('trash.unknown')}</span></th>
              <td className="num opt">{l.deleted_at ? day(l.deleted_at) : ''}</td>
              <td className="num"><b>{l.bytes === null ? t('trash.no-size') : size(l.bytes)}</b></td>
            </tr>
          )
        })}
      </Table>
      {list.lines.length > MOST && <p className="sub gap">{t('trash.more', { count: list.lines.length - MOST })}</p>}
      {list.lines.some((l) => l.cleaning) && <div className="gap"><Note action={<Button look="quiet" onClick={() => go({ page: 'history' })}>{t('dashboard.history')}</Button>}>{t('trash.note')}</Note></div>}
      {app.overview?.system === 'macos' && <Empty icon={Info} title={t('trash.mac')} text={t('trash.mac.text')} />}
    </Page>
  )
}
