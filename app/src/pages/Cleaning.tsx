import { Circle, CircleX, Info } from 'lucide-react'
import { useEffect, useState } from 'react'
import { cancel, go } from '../actions'
import { call, failure } from '../engine/call'
import type { Failure, Run } from '../engine/types'
import { capital, number, size, when } from '../format'
import { Button, Empty, Head, Loading, Note, Page, Progress, Rich, Table, problemText, whyText } from '../parts/basics'
import { Ledger } from '../parts/Ledger'
import { SaySometimes } from '../parts/Say'
import { isBusy, set, useApp } from '../state'
import { t } from '../text'
import { homeDrive } from './Dashboard'

export function Cleaning() {
  const app = useApp()
  const { job, plan } = app
  const home = <Button look="primary" onClick={() => go({ page: 'dashboard' })}>{t('close')}</Button>
  if (job?.failure) {
    const p = problemText(job.failure)
    return <Page head={<Head title={t('cleaning.failed')} />}><Empty icon={CircleX} title={p.title} text={p.text}>{home}</Empty></Page>
  }
  if (!isBusy(job) || job?.kind !== 'clean') {
    return <Page head={<Head title={t('job.clean')} />}><Empty icon={Circle} title={t('cleaning.none')}>{home}</Empty></Page>
  }
  const gone = plan?.method === 'delete'
  const all = job.total ?? 0
  const step = job.files ? t(gone ? 'cleaning.at.delete' : 'cleaning.at') : t('cleaning.record')
  const count = t('cleaning.of', { done: number(job.files), all: number(all) })
  const stopping = job.state === 'stopping'
  return (
    <Page
      head={
        <>
          <Head title={t('cleaning')} text={t(gone ? 'cleaning.text.delete' : 'cleaning.text')} />
          {plan && <Ledger drive={homeDrive(app)} label={t('ledger.moving')} parts={plan.lines.map((l) => ({ name: l.name, bytes: l.bytes, on: true }))} />}
        </>
      }
      bar={
        <>
          <p className="say sub">{t(gone ? 'cleaning.stop.delete' : 'cleaning.stop.text')}</p>
          <Button onClick={() => void cancel()} disabled={stopping}>{stopping ? t('scanning.stopping') : t('cleaning.stop')}</Button>
        </>
      }
    >
      <SaySometimes text={`${step}. ${count}`} />
      <div className="field apart"><h2>{step}</h2><span className="sub">{count}</span></div>
      <Progress label={t('job.clean')} value={job.files} max={all} />
      <p className="sub gap">{t('cleaning.record.text')}</p>
    </Page>
  )
}

export function Result({ id }: { id: string }) {
  const app = useApp()
  const drive = homeDrive(app)
  const [run, setRun] = useState<Run | null>(null)
  const [problem, setProblem] = useState<Failure | null>(null)
  useEffect(() => {
    call('get_run', { run: id }).then(setRun, (e: unknown) => setProblem(failure(e)))
  }, [id])
  const refused = run?.state === 'returned'
  useEffect(() => {
    if (refused) set({ trashRefused: true })
  }, [refused])

  if (problem) return <Page head={<Head title={t('job.clean')} />}><Note kind="err"><b>{problemText(problem).title}.</b> {problemText(problem).text}</Note></Page>
  if (!run) return <Page head={<Head title={t('job.clean')} />}><Loading title={t('result.measuring')} text={t('result.measuring.text')} /></Page>

  const finish = <Button look="primary" onClick={() => go({ page: 'dashboard' })}>{t('result.finish')}</Button>
  const again = <Button look="primary" onClick={() => go({ page: app.tool === 'rules' ? 'quick' : 'deep' })}>{t('result.again')}</Button>
  if (run.cleaned === 0) {
    return (
      <Page head={<Head title={t(refused ? 'result.returned' : 'result.none')} />}>
        <Empty icon={refused ? CircleX : Info} title={t(refused ? 'result.returned' : 'result.none')} text={t(refused ? 'result.returned.text' : 'result.none.text')}>{again}<Button onClick={() => go({ page: 'dashboard' })}>{t('close')}</Button></Empty>
      </Page>
    )
  }
  const aside = (run.set_aside ?? 0) > 0
  const gone = run.method === 'delete'
  const stayed = run.stayed.reduce((n, r) => n + r.files, 0)
  const text = [t('result.done', { when: when(run.finished_at ?? run.started_at) }), run.state === 'stopped' ? t('result.stopped') : stayed ? t('result.stayed', { count: stayed }) : '']
  return (
    <Page
      head={<Head title={t(gone ? 'result.deleted' : aside ? 'result.aside' : 'result.trash', { size: size(run.bytes) })} text={text.join(' ')} />}
      bar={
        <>
          <p className="say sub">{t('result.recorded')}</p>
          {!gone && <Button onClick={() => go({ page: 'history', run: run.id })}>{t('result.put-back')}</Button>}
          {finish}
        </>
      }
    >
      <div className="three">
        <div><p className="sub">{t(gone ? 'result.deleted.what' : 'result.moved')}</p><p className="big">{size(run.bytes)}</p><p className="sub small">{t('files', { count: run.cleaned })}</p></div>
        <div><p className="sub">{t('result.free')}</p><p className="big">{drive ? size(drive.free) : ''}</p><p className="sub small">{t(gone ? 'result.deleted.free' : aside ? 'result.aside.free' : 'result.free.text')}</p></div>
        {!gone && <div><p className="sub">{t(aside ? 'result.after.aside' : 'result.after')}</p><p className="big">{drive ? size(drive.free + run.bytes) : ''}</p><p className="sub small">{t('result.after.text')}</p></div>}
      </div>
      <Note><Rich text={t(gone ? 'result.deleted.note' : aside ? 'result.aside.note' : 'result.note')} /></Note>
      {stayed > 0 && (
        <>
          <h2>{t('result.left')}</h2>
          <Table name={t('result.left')} columns={[{ text: t('result.left.reason') }, { text: t('found.files'), look: 'num' }]}>
            {run.stayed.map((r) => <tr key={r.why.code}><th scope="row">{capital(whyText(r.why))}</th><td className="num">{number(r.files)}</td></tr>)}
          </Table>
          <div className="btns gap"><Button look="quiet" id="stayed" onClick={() => go({ page: 'run-files', run: run.id })}>{t('result.left.show')}</Button></div>
        </>
      )}
    </Page>
  )
}
