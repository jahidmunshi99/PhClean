import { History as Clock, Undo2 } from 'lucide-react'
import { useCallback, useEffect, useState } from 'react'
import { back, go, refresh } from '../actions'
import { call, failure } from '../engine/call'
import type { Failure, Restored, Run } from '../engine/types'
import { capital, number, size, when } from '../format'
import { Ask } from '../parts/Ask'
import { Button, Empty, Head, Icon, Loading, Note, Page, Table, problemText, whyText } from '../parts/basics'
import { FileList } from '../parts/FileList'
import { has, t } from '../text'

function status(run: Run) {
  if (run.cleaned === 0 && run.state !== 'returned') return t('history.status.empty')
  if (run.method === 'delete' && run.state === 'done') return t('history.status.deleted')
  const key = `history.status.${run.state}`
  return has(key) ? t(key) : run.state
}

const toolName = (tool: string) => {
  const key = `history.tool.${tool}`
  return has(key) ? t(key) : tool
}

export function History({ id }: { id?: string }) {
  const [runs, setRuns] = useState<Run[] | null>(null)
  const [at, setAt] = useState(id)
  const [run, setRun] = useState<Run | null>(null)
  const [problem, setProblem] = useState<Failure | null>(null)
  const [asking, setAsking] = useState(false)
  const [restored, setRestored] = useState<Restored | null>(null)

  const load = useCallback(async () => {
    const all = await call('get_history')
    setRuns(all)
    setAt((old) => old ?? all[0]?.id)
  }, [])
  useEffect(() => {
    load().catch((e: unknown) => setProblem(failure(e)))
  }, [load])
  useEffect(() => {
    if (!at) return
    let mine = true
    setRun(null)
    call('get_run', { run: at }).then((r) => mine && setRun(r), (e: unknown) => setProblem(failure(e)))
    return () => {
      mine = false
    }
  }, [at])

  const putBack = async (r: Run) => {
    try {
      setRestored(await call('restore_items', { run: r.id, positions: [] }))
      setRun(await call('get_run', { run: r.id }))
      await refresh()
    } catch (e) {
      setProblem(failure(e))
    }
    setAsking(false)
  }

  const head = <Head title={t('history')} text={t('history.text')} />
  if (!runs && !problem) return <Page head={head}><Loading title={t('history.loading')} /></Page>
  if (runs?.length === 0) {
    return <Page head={head}><Empty icon={Clock} title={t('history.empty')} text={t('history.empty.text')}><Button look="primary" onClick={() => go({ page: 'quick' })}>{t('job.quick')}</Button></Empty></Page>
  }
  const shown = runs?.find((r) => r.id === at)
  const title = shown ? t('history.details', { when: when(shown.started_at) }) : ''
  return (
    <Page head={head}>
      {problem && <Note kind="err"><b>{problemText(problem).title}.</b> {problemText(problem).text}</Note>}
      <div className="cols">
        <section>
          <Table name={t('history')} columns={[{ text: t('history.when') }, { text: t('history.moved'), look: 'num' }, { text: t('history.skipped'), look: 'num opt' }, { text: t('history.status') }]}>
            {runs?.map((r) => (
              <tr key={r.id} aria-current={r.id === at ? 'true' : undefined}>
                <th scope="row">
                  <button type="button" className="text" data-key={r.id} onClick={() => { setRestored(null); setAt(r.id) }}>{capital(when(r.started_at))}</button>
                  <span className="path">{toolName(r.tool)}</span>
                </th>
                <td className="num"><b>{size(r.bytes)}</b></td>
                <td className="num opt">{number(r.skipped + r.failed)}</td>
                <td>{status(r)}</td>
              </tr>
            ))}
          </Table>
        </section>
        {shown && (
          <section aria-label={title}>
            <h2 aria-live="polite">{title}</h2>
            {restored && (
              <div role="status" className="gap">
                <Note>
                  <b>{t('history.returned', { count: restored.returned })}</b>
                  {restored.stayed.map((s) => <p key={s.why.code}>{t('files', { count: s.files })}: {whyText(s.why)}</p>)}
                </Note>
              </div>
            )}
            <dl className="facts">
              <dt>{t('history.moved')}</dt><dd>{t('files', { count: shown.cleaned })}, {size(shown.bytes)}</dd>
              <dt>{t('history.skipped')}</dt><dd>{t('files', { count: shown.skipped + shown.failed })}</dd>
              <dt>{t('history.can-return')}</dt><dd>{run?.id === at ? t('files', { count: run?.can_return ?? 0 }) : t('history.checking')}</dd>
            </dl>
            <div className="btns">
              <Button look="primary" disabled={!run?.can_return} onClick={() => setAsking(true)}><Icon as={Undo2} />{t('history.put-back')}</Button>
              <Button id="show" onClick={() => go({ page: 'run-files', run: shown.id })}>{t('history.show')}</Button>
            </div>
            <p className="sub small gap">{t('history.rules')}</p>
          </section>
        )}
      </div>
      {asking && run && (
        <Ask question={t('history.ask', { count: run.can_return ?? 0 })} act={t('history.ask.act')} acting={t('confirm.starting')} onNo={() => setAsking(false)} onYes={() => putBack(run)}>
          <p>{t('history.ask.text')}</p>
        </Ask>
      )}
    </Page>
  )
}

export function RunFiles({ id }: { id: string }) {
  const [run, setRun] = useState<Run | null>(null)
  const load = useCallback((search: string, offset: number, limit: number) => call('get_run_files', { run: id, search, stayed: false, offset, limit }), [id])
  useEffect(() => {
    call('get_run', { run: id }).then(setRun, () => setRun(null))
  }, [id])
  const title = run ? t('history.files', { when: when(run.started_at) }) : t('history')
  return (
    <Page head={<Head title={title} text={run ? t('files.text.look', { files: t('files', { count: run.cleaned }), size: size(run.bytes) }) : ''} />} bar={<><p className="say" /><Button onClick={() => back({ page: 'history', run: id })}>{t('back')}</Button></>}>
      <FileList name={title} load={load} third={{ title: t('history.status'), cell: (l) => (l.why ? whyText(l.why) : l.can_return ? t('state.done') : l.state === 'restored' ? t('state.returned') : t('state.stayed')) }} />
    </Page>
  )
}
