import { Circle, CircleCheck, CircleX, Eye, Lock, ShieldCheck, TriangleAlert, Undo2 } from 'lucide-react'
import { type ReactNode, useEffect, useState } from 'react'
import { attempt, choose, go, refresh } from '../actions'
import { call, failure } from '../engine/call'
import type { Access, Decision, Failure } from '../engine/types'
import { honest, number, when } from '../format'
import { Button, Head, Icon, Note, ProblemNote, Rich } from '../parts/basics'
import { useApp } from '../state'
import { t } from '../text'

/** A page without side bar. */
const Bare = ({ children }: { children: ReactNode }) => <main className="center"><div className="wrap">{children}</div></main>

const done = () => attempt(async () => {
  await choose('welcome', 'done')
  go({ page: 'dashboard' })
})

export function Welcome() {
  return (
    <Bare>
      <img className="logo" src="/icon.svg" alt="" width="56" height="56" />
      <Head title={t('welcome')} text={t('welcome.text')} />
      <ul className="points promises">
        <li><Icon as={Eye} />{t('welcome.look')}</li>
        <li><Icon as={Undo2} />{t('welcome.back')}</li>
        <li><Icon as={ShieldCheck} />{t('welcome.private')}</li>
      </ul>
      <div className="btns"><Button look="primary" onClick={() => go({ page: 'setup' })}>{t('welcome.setup')}</Button><Button onClick={() => void done()}>{t('welcome.skip')}</Button></div>
    </Bare>
  )
}

const steps = ['setup.how', 'setup.access', 'setup.look'] as const

export function Setup() {
  const { settings } = useApp()
  const [at, setAt] = useState(0)
  const [access, setAccess] = useState<Access[] | null>(null)
  const [problem, setProblem] = useState<Failure | null>(null)
  useEffect(() => {
    call('get_access').then(setAccess, (e: unknown) => setProblem(failure(e)))
  }, [])
  const theme = settings.theme ?? 'system'
  return (
    <Bare key={at}>
      <ol className="steps" aria-label={t('setup.steps')}>
        {steps.map((s, n) => <li key={s} aria-current={n === at ? 'step' : undefined}><Icon as={n < at ? CircleCheck : Circle} />{t(s)}</li>)}
      </ol>
      <Head key={at} title={t(`${steps[at] ?? 'setup.how'}.title`)} text={t('setup.at', { at: at + 1, all: steps.length })} />
      {problem && <ProblemNote problem={problem} />}
      {at === 0 && <ol className="numbered">{(['setup.1', 'setup.2', 'setup.3', 'setup.4', 'setup.5'] as const).map((k) => <li key={k}><Rich text={t(k)} /></li>)}</ol>}
      {at === 1 && (
        <>
          <p className="sub gap">{t('access.text')}</p>
          <ul className="points">{access?.map((a) => <li key={a.path}><Icon as={a.state === 'open' ? CircleCheck : Lock} /><span>{t(`access.${a.place}` as 'access.home')}: {t(a.state === 'open' ? 'access.open' : 'access.closed')}<span className="path small block">{honest(a.path)}</span></span></li>) ?? <li>{t('access.checking')}</li>}</ul>
        </>
      )}
      {at === 2 && (
        <fieldset className="gap">
          <legend><h2>{t('settings.theme')}</h2></legend>
          {(['system', 'light', 'dark'] as const).map((v) => <label key={v} className="choice"><input type="radio" name="theme" checked={theme === v} onChange={() => void attempt(() => choose('theme', v))} /><b>{t(`settings.theme.${v}`)}</b></label>)}
          <p className="sub gap">{t('setup.later')}</p>
        </fieldset>
      )}
      <div className="btns gap">
        {at < steps.length - 1 ? <Button look="primary" onClick={() => setAt(at + 1)}>{t('setup.next')}</Button> : <Button look="primary" onClick={() => void done()}>{t('setup.finish')}</Button>}
        <Button onClick={() => (at ? setAt(at - 1) : go({ page: 'welcome' }))}>{t('back')}</Button>
        {at < steps.length - 1 && <Button look="quiet" onClick={() => void done()}>{t('welcome.skip')}</Button>}
      </div>
    </Bare>
  )
}

export function Recovery() {
  const { overview } = useApp()
  const [decision, setDecision] = useState<Decision>('put_back')
  const [problem, setProblem] = useState<Failure | null>(null)
  const [going, setGoing] = useState(false)
  const r = overview?.recovery
  if (!r) return <Bare><Head title={t('recovery.none')} /><div className="btns gap"><Button look="primary" onClick={() => go({ page: 'dashboard' })}>{t('close')}</Button></div></Bare>
  const decide = async () => {
    setGoing(true)
    try {
      const run = await call('resolve_recovery', { decision })
      await refresh()
      go({ page: 'history', run: run.id })
    } catch (e) {
      setProblem(failure(e))
      setGoing(false)
    }
  }
  const aside = t('files', { count: r.set_aside + r.finished })
  return (
    <Bare>
      <p className="mark review"><Icon as={TriangleAlert} />{t('recovery.mark')}</p>
      <Head title={t('recovery')} text={t('recovery.text', { when: when(r.started_at) })} />
      {problem && <ProblemNote problem={problem} />}
      <div className="three">
        <div><p className="sub">{t('recovery.aside')}</p><p className="big">{number(r.set_aside + r.finished)}</p></div>
        <div><p className="sub">{t('recovery.place')}</p><p className="big">{number(r.at_place)}</p></div>
        <div><p className="sub">{t('recovery.unknown')}</p><p className="big">{number(r.unknown)}</p></div>
      </div>
      <fieldset>
        <legend><h2>{t('recovery.what')}</h2></legend>
        <label className="choice"><input type="radio" name="decision" checked={decision === 'put_back'} onChange={() => setDecision('put_back')} aria-describedby="put-back" /><b>{t('history.put-back')}</b><span id="put-back">{t('recovery.put-back', { files: aside })}</span></label>
        <label className="choice"><input type="radio" name="decision" checked={decision === 'finish'} onChange={() => setDecision('finish')} aria-describedby="finish" /><b>{t('recovery.finish')}</b><span id="finish">{t('recovery.finish.text', { files: aside })}</span></label>
      </fieldset>
      <div className="gap"><Note>{t('recovery.note')}</Note></div>
      {r.unknown > 0 && <Note kind="warn"><Icon as={CircleX} />{t('recovery.unknown.text')}</Note>}
      <div className="btns"><Button look="primary" disabled={going} onClick={() => void decide()}>{going ? t('confirm.starting') : t('preview.continue')}</Button><Button disabled={going} onClick={() => go({ page: 'dashboard' })}>{t('recovery.later')}</Button></div>
    </Bare>
  )
}
