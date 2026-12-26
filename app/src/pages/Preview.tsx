import { Clock, FileCheck } from 'lucide-react'
import { useCallback, useEffect, useState } from 'react'
import { back, go, makePlan, runPlan } from '../actions'
import { call, failure } from '../engine/call'
import type { Failure, Method } from '../engine/types'
import { clock, size } from '../format'
import { Ask } from '../parts/Ask'
import { Button, Empty, Head, Loading, Mark, Note, Page, Table, kindOf, problemText, whyText } from '../parts/basics'
import { FileList } from '../parts/FileList'
import { Ledger } from '../parts/Ledger'
import { get, set, useApp } from '../state'
import { t } from '../text'
import { homeDrive } from './Dashboard'
import { stopReason } from './Clean'

const from = { rules: 'junk', duplicates: 'duplicates', large_files: 'large' } as const

function leave() {
  set({ plan: null })
  back({ page: from[get().tool] })
}
const change = <Button onClick={leave}>{t('preview.change')}</Button>
const head = <Head title={t('preview')} />

export function Preview() {
  const app = useApp()
  const { plan, planUntil, trashRefused } = app
  const [problem, setProblem] = useState<Failure | null>(null)
  const [old, setOld] = useState(false)
  // With "Ask me each time" nothing is chosen at first.
  const [how, setHow] = useState<Method | 'aside' | null>(app.settings.first_method === 'ask' ? null : 'trash')
  const aside = how === 'aside'
  const [asking, setAsking] = useState(false)

  const check = useCallback(() => {
    setProblem(null)
    setOld(false)
    set({ plan: null })
    makePlan('trash').catch((e: unknown) => setProblem(failure(e)))
  }, [])

  /** The engine checks every file again for the other way, because more rules apply before something is deleted for good. */
  const choose = (next: Method | 'aside') => {
    setHow(next)
    const method = next === 'delete' ? 'delete' : 'trash'
    if (get().plan?.method !== method) makePlan(method).catch((e: unknown) => setProblem(failure(e)))
  }

  const run = async () => {
    if (!plan) return
    try {
      await runPlan(plan, aside)
    } catch (e) {
      setAsking(false)
      // The user said no in the dialog of the system. Nothing happened.
      if (failure(e).code !== 'NOT_CONFIRMED') setProblem(failure(e))
    }
  }

  // Coming back from the list of files keeps the plan. Every other way makes a new one.
  useEffect(() => {
    if (!get().plan) check()
  }, [check])

  useEffect(() => {
    if (!plan) return
    const timer = setTimeout(() => {
      setAsking(false)
      setOld(true)
    }, planUntil - Date.now())
    return () => clearTimeout(timer)
  }, [plan, planUntil])

  if (problem?.code === 'PLAN_EMPTY' || plan?.files === 0) {
    return <Page head={head}><Empty icon={FileCheck} title={t('preview.empty')} text={t('preview.empty.text')}><Button look="primary" onClick={() => go({ page: app.tool === 'rules' ? 'quick' : 'deep' })}>{t('scanning.again')}</Button>{change}</Empty></Page>
  }
  if (old || problem?.code === 'PLAN_NOT_VALID') {
    return <Page head={head}><Empty icon={Clock} title={t('preview.old')} text={t('preview.old.text')}><Button look="primary" onClick={check}>{t('preview.check-again')}</Button>{change}</Empty></Page>
  }
  if (problem) {
    const p = problemText(problem)
    return <Page head={head}><Note kind="err" action={<Button onClick={check}>{t('try-again')}</Button>}><b>{p.title}.</b> {p.text}</Note>{change}</Page>
  }
  if (!plan) return <Page head={head}><Loading title={t('preview.checking')} text={t('preview.checking.text')} /></Page>

  const amount = size(plan.bytes)
  const stop = app.overview?.mode === 'look' ? t('preview.look') : stopReason(app)
  const ready = how !== null && plan.method === (how === 'delete' ? 'delete' : 'trash')
  const lines = plan.lines.filter((l) => l.files > 0).map((l) => ({ ...l, name: l.name || t(`tool.${app.tool}`) }))
  const words = aside ? 'confirm.aside' : 'confirm.trash'
  const text = !aside && app.tool !== 'rules' ? 'confirm.single.text' : `${words}.text` as const
  return (
    <Page
      head={
        <>
          <Head title={t('preview')} text={t('preview.text')}>{change}</Head>
          <Ledger drive={homeDrive(app)} parts={lines.map((l) => ({ name: l.name, bytes: l.bytes, on: true }))} label={t('ledger.selected')} />
        </>
      }
      bar={
        <>
          <p className="say sub">{stop ?? (how === null ? t('preview.none') : null) ?? t('preview.until', { time: clock(new Date(planUntil)) })}</p>
          <Button onClick={leave}>{t('cancel')}</Button>
          {/* Deletion is confirmed in a dialog of the system, outside of this page. */}
          <Button look={how === 'delete' ? 'danger' : 'primary'} onClick={() => (how === 'delete' ? void run() : setAsking(true))} disabled={stop !== null || !ready}>{t(how === 'delete' ? 'preview.delete' : 'preview.continue')}</Button>
        </>
      }
    >
      <div className="cols">
        <section>
          <h2>{t(how === 'delete' ? 'preview.to.delete' : 'preview.to', { size: amount })}</h2>
          <Table name={t('preview.what')} columns={[{ text: t('preview.what') }, { text: t('preview.class'), look: 'opt' }, { text: t('found.files'), look: 'num' }, { text: t('found.size'), look: 'num' }]}>
            {lines.map((l) => (
              <tr key={l.name}><th scope="row">{l.name}</th><td className="opt"><Mark kind={kindOf({ class: l.class, locked: null })} /></td><td className="num">{t('files', { count: l.files })}</td><td className="num"><b>{size(l.bytes)}</b></td></tr>
            ))}
          </Table>
          <div className="btns gap"><Button look="quiet" id="every" onClick={() => go({ page: 'plan-files' })}>{t('preview.every')}</Button></div>
        </section>
        <section>
          <fieldset>
            <legend><h2>{t('preview.how')}</h2></legend>
            <label className="choice">
              <input type="radio" name="how" checked={how === 'trash'} onChange={() => choose('trash')} aria-describedby="how-trash" />
              <b>{t('preview.trash')}</b><span id="how-trash">{t(app.tool === 'rules' ? 'preview.trash.text' : 'preview.trash.single')}</span>
            </label>
            {trashRefused && (
              <label className="choice">
                <input type="radio" name="how" checked={aside} onChange={() => choose('aside')} aria-describedby="how-aside" />
                <b>{t('preview.aside')}</b><span id="how-aside">{t('preview.aside.text', { size: amount })}</span>
              </label>
            )}
            <label className={plan.can_delete ? 'choice' : 'choice off'}>
              <input type="radio" name="how" checked={how === 'delete'} disabled={!plan.can_delete} onChange={() => choose('delete')} aria-describedby="how-delete" />
              <b>{t('preview.delete')}</b><span id="how-delete">{plan.can_delete ? t('preview.delete.text', { size: amount }) : t(app.tool === 'rules' ? 'preview.delete.off' : 'preview.delete.picked')}</span>
            </label>
          </fieldset>
          <h2 className="gap">{t('preview.left')}</h2>
          {plan.refused.length === 0 ? <p className="sub">{t('preview.left.none')}</p> : (
            <>
              <ul className="sub">{plan.refused.map((r) => <li key={r.why.reason + r.why.code}>{t('files', { count: r.files })}: {whyText(r.why)}</li>)}</ul>
              <p className="sub">{t('preview.left.stay')}</p>
            </>
          )}
        </section>
      </div>
      {asking && (
        <Ask
          question={t(words, { size: amount })}
          act={t(`${words}.act`)}
          acting={t('confirm.starting')}
          onNo={() => setAsking(false)}
          onYes={run}
        >
          <p>{t(text, { count: plan.files, kinds: t('kinds', { count: lines.length }) })}</p>
          <p className="sub">{t(`${words}.back`)}</p>
        </Ask>
      )}
    </Page>
  )
}

export function PlanFiles() {
  const { plan, tool } = useApp()
  const id = plan?.id ?? 0
  const load = useCallback((search: string, offset: number, limit: number) => call('get_plan', { plan: id, search, offset, limit }), [id])
  return (
    <Page
      head={<Head title={t('preview.files')} text={plan ? t('files.text.look', { files: t('files', { count: plan.files }), size: size(plan.bytes) }) : ''} />}
      bar={<><p className="say sub">{t('preview.text')}</p><Button onClick={() => back({ page: 'preview' })}>{t('back')}</Button></>}
    >
      <FileList name={t('preview.files')} load={load} third={{ title: t('files.kind'), cell: (l) => (l.why ? t('preview.stays', { why: whyText(l.why) }) : l.category || t(`tool.${tool}`)) }} />
    </Page>
  )
}
