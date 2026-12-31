import { CircleCheck, ExternalLink, FolderX, Lock, Plus } from 'lucide-react'
import { type ReactNode, useEffect, useId, useState } from 'react'
import { choose, go, refresh } from '../actions'
import { call, failure } from '../engine/call'
import type { Access as Place, Exclusion, Failure, Stored } from '../engine/types'
import { honest, size } from '../format'
import { Ask } from '../parts/Ask'
import { Button, Empty, Head, Icon, Loading, Note, Page, ProblemNote, Rich, Select, Table } from '../parts/basics'
import { Sheet } from '../parts/Sheet'
import { Tabs } from '../parts/Tabs'
import { type PageName, set, useApp } from '../state'
import type { LicenseList } from '../../../tools/licenses.mjs'
import { t } from '../text'
import { copySizes, depths } from '../text/names'

type At = Extract<PageName, 'settings' | 'exclusions' | 'privacy' | 'access' | 'about'>

function SettingsPage({ at, text, children, act }: { at: At; text: string; children: ReactNode; act?: ReactNode }) {
  const pages: [At, string][] = [['settings', t('settings.general')], ['exclusions', t('settings.exclusions')], ['privacy', t('settings.privacy')], ['access', t('settings.access')], ['about', t('settings.about')]]
  return <Page head={<><Head title={t('nav.settings')} text={text}>{act}</Head><Tabs name={t('nav.settings')} at={at} pages={pages} /></>}>{children}</Page>
}

function Line({ title, text, children }: { title: string; text: string; children: (id: string) => ReactNode }) {
  const id = useId()
  return <div className="set"><div><h3>{title}</h3><p id={id}>{text}</p></div><div>{children(id)}</div></div>
}

/** Asks the system to open one of the fixed pages of PhClean in the browser. */
function Browser({ page, about, onProblem, children }: { page: string; about?: string; onProblem: (p: Failure | null) => void; children: string }) {
  const open = () => {
    onProblem(null)
    call('open_page', { page }).catch((e: unknown) => onProblem(failure(e)))
  }
  return <Button name={`${children}, ${t('about.browser')}`} about={about} onClick={open}>{children}<Icon as={ExternalLink} /></Button>
}

/** The list is large, so it is a file of its own that loads when someone asks for it. */
function Licenses({ onClose }: { onClose: () => void }) {
  const [all, setAll] = useState<LicenseList | null>(null)
  useEffect(() => {
    void import('virtual:licenses').then((m) => setAll(m.default))
  }, [])
  return (
    <Sheet title={t('about.licenses')} onClose={onClose}>
      {!all ? <Loading title={t('files.loading')} /> : (
        <ul className="licenses" aria-label={t('about.licenses.list')}>
          {all.works.map((w) => (
            <li key={`${w.name} ${w.version}`}><details><summary>{w.name} {w.version}<span className="sub"> {w.license}</span></summary>{w.texts.map((n) => <pre key={n}>{all.texts[n]}</pre>)}</details></li>
          ))}
        </ul>
      )}
    </Sheet>
  )
}

export function Settings() {
  const { settings } = useApp()
  const [problem, setProblem] = useState<Failure | null>(null)
  const save = (key: string) => (value: string) => {
    setProblem(null)
    choose(key, value).catch((e: unknown) => setProblem(failure(e)))
  }
  const list = (key: string, title: string, text: string, first: string, options: [string, string][]) => (
    <Line title={title} text={text}>{(about) => <Select hidden label={title} about={about} value={settings[key] ?? first} options={options} onChange={save(key)} />}</Line>
  )
  return (
    <SettingsPage at="settings" text={t('settings.text')}>
      {problem && <ProblemNote problem={problem} />}
      <section>
        <h2>{t('settings.look')}</h2>
        {list('theme', t('settings.theme'), t('settings.theme.text'), 'system', [['system', t('settings.theme.system')], ['light', t('settings.theme.light')], ['dark', t('settings.theme.dark')]])}
        {list('language', t('settings.language'), t('settings.language.text'), 'en', [['en', 'English']])}
        {list('rows', t('settings.rows'), t('settings.rows.text'), 'normal', [['normal', t('settings.rows.normal')], ['compact', t('settings.rows.compact')]])}
      </section>
      <section>
        <h2 className="gap">{t('settings.scanning')}</h2>
        <Line title={t('quick.developer')} text={t('settings.developer.text')}>{(about) => <input type="checkbox" aria-label={t('quick.developer')} aria-describedby={about} checked={settings['rule.developer'] === 'on'} onChange={(e) => save('rule.developer')(e.target.checked ? 'on' : 'off')} />}</Line>
        {list('duplicate_min_size', t('settings.copies'), t('settings.copies.text'), copySizes[0]?.[0] ?? '', copySizes)}
        {list('scan_depth', t('settings.depth'), t('settings.depth.text'), 'all', depths())}
      </section>
      <section>
        <h2 className="gap">{t('settings.cleaning')}</h2>
        {list('first_method', t('settings.first'), t('settings.first.text'), 'trash', [['trash', t('trash')], ['ask', t('settings.first.ask')]])}
        {list('history_days', t('settings.history'), t('settings.history.text'), '90', [['30', t('settings.days', { days: 30 })], ['90', t('settings.days', { days: 90 })], ['365', t('settings.year')]])}
      </section>
    </SettingsPage>
  )
}

/** The log is shown completely before it can be saved. */
function LogSheet({ onClose }: { onClose: () => void }) {
  const [text, setText] = useState<string | null>(null)
  const [saved, setSaved] = useState(false)
  const [problem, setProblem] = useState<Failure | null>(null)
  useEffect(() => {
    call('get_log').then((l) => setText(l.text), (e: unknown) => setProblem(failure(e)))
  }, [])
  const failed = (e: unknown) => setProblem(failure(e))
  const save = () => call('save_report', { what: 'log', format: 'txt', hide: true }).then(setSaved, failed)
  return (
    <Sheet title={t('privacy.logs.title')} onClose={onClose}>
      {problem && <ProblemNote problem={problem} />}
      {text === null ? !problem && <Loading title={t('files.loading')} /> : text ? <pre className="log" tabIndex={0} role="region" aria-label={t('privacy.logs.lines')}>{text}</pre> : <p>{t('privacy.logs.empty')}</p>}
      {text && (
        <div className="btns gap">
          <Button onClick={() => void save()}>{t('privacy.logs.save')}</Button>
          <Button look="quiet" onClick={() => void call('clear_log').then((l) => setText(l.text), failed)}>{t('privacy.logs.delete')}</Button>
        </div>
      )}
      <p role="status" className="sub">{saved && t('report.saved')}</p>
    </Sheet>
  )
}

export function Exclusions() {
  const [type, setType] = useState('')
  const [all, setAll] = useState<Exclusion[] | null>(null)
  const [problem, setProblem] = useState<Failure | null>(null)
  const [asking, setAsking] = useState<Exclusion | null>(null)
  useEffect(() => {
    call('get_exclusions').then(setAll, (e: unknown) => setProblem(failure(e)))
  }, [])
  const add = (kind: string, file: boolean) => {
    setProblem(null)
    call('add_exclusion', { kind, file, item: null, file_type: null }).then(setAll, (e: unknown) => setProblem(failure(e)))
  }
  const addType = () => {
    setProblem(null)
    call('add_exclusion', { kind: 'name', file: false, item: null, file_type: type }).then((now) => {
      setAll(now)
      setType('')
    }, (e: unknown) => setProblem(failure(e)))
  }
  const remove = async (e: Exclusion) => {
    try {
      setAll(await call('remove_exclusion', { id: e.id }))
    } catch (f) {
      setProblem(failure(f))
    }
    setAsking(null)
  }
  return (
    <SettingsPage at="exclusions" text={t('exclusions.text')}>
      {problem && <ProblemNote problem={problem} />}
      <div className="tools">
        <Button look="primary" onClick={() => add('path', false)}><Icon as={Plus} />{t('exclusions.folder')}</Button>
        <Button onClick={() => add('path', true)}><Icon as={Plus} />{t('exclusions.file')}</Button>
        <Button onClick={() => add('keep', false)}><Icon as={Plus} />{t('exclusions.keep')}</Button>
      </div>
      <form
        className="tools"
        onSubmit={(e) => {
          e.preventDefault()
          addType()
        }}
      >
        <label className="field">{t('exclusions.type')}<input type="text" className="short" value={type} aria-describedby="type-text" maxLength={24} spellCheck={false} autoCapitalize="off" autoCorrect="off" onChange={(e) => setType(e.target.value)} /></label>
        <Button onClick={addType} disabled={!type.trim()}>{t('exclusions.type.add')}</Button>
        <span className="sub small" id="type-text">{t('exclusions.type.text')}</span>
      </form>
      {!all && !problem && <Loading title={t('files.loading')} />}
      {all?.length === 0 && <Empty icon={FolderX} title={t('exclusions.none')} text={t('exclusions.none.text')} />}
      {all && all.length > 0 && (
        <Table name={t('settings.exclusions')} columns={[{ text: t('exclusions.excluded') }, { text: t('exclusions.applies') }, { text: <span className="vh">{t('dashboard.action')}</span>, look: 'num' }]}>
          {all.map((e) => (
            <tr key={`${e.kind}${e.value}`}>
              <th scope="row">{honest(e.value)}{!e.found && <span className="path">{t('exclusions.missing')}</span>}</th>
              <td>{t(e.kind === 'keep' ? 'exclusions.applies.keep' : e.kind === 'name' ? 'exclusions.applies.name' : 'exclusions.applies.path')}</td>
              <td className="num"><Button look="quiet" name={`${t('exclusions.remove')} ${honest(e.value)}`} onClick={() => setAsking(e)}>{t('exclusions.remove')}</Button></td>
            </tr>
          ))}
        </Table>
      )}
      <h2 className="gap">{t('exclusions.always')}</h2>
      <p className="sub">{t('exclusions.always.text')}</p>
      <ul className="points">{(['exclusions.system', 'exclusions.secrets', 'exclusions.apps', 'exclusions.personal'] as const).map((k) => <li key={k}><Icon as={Lock} />{t(k)}</li>)}</ul>
      {asking && <Ask question={t('exclusions.ask')} act={t('exclusions.remove')} acting={t('exclusions.remove')} onNo={() => setAsking(null)} onYes={() => remove(asking)}><p>{honest(asking.value)}</p><p className="sub">{t('exclusions.ask.text')}</p></Ask>}
    </SettingsPage>
  )
}

export function Privacy() {
  const { settings } = useApp()
  const [log, setLog] = useState(false)
  const [stored, setStored] = useState<Stored | null>(null)
  const [problem, setProblem] = useState<Failure | null>(null)
  const [asking, setAsking] = useState<'scan' | 'history' | null>(null)
  const [saved, setSaved] = useState(false)
  useEffect(() => {
    call('get_stored').then(setStored, (e: unknown) => setProblem(failure(e)))
  }, [])
  const forget = async (what: 'scan' | 'history') => {
    try {
      if (what === 'history') await call('clear_history')
      else {
        await call('forget_scan')
        set({ found: null, picked: new Set(), without: new Map(), copies: new Map(), keep: new Map(), large: new Map(), plan: null })
      }
      await refresh()
      setStored(await call('get_stored'))
    } catch (e) {
      setProblem(failure(e))
    }
    setAsking(null)
  }
  const report = () => call('save_report', { what: 'history', format: 'csv', hide: true }).then(setSaved, (e: unknown) => setProblem(failure(e)))
  const lines = stored && ([
    { what: 'scan', title: t('privacy.scan'), text: t('privacy.scan.text'), bytes: stored.scan },
    { what: 'history', title: t('nav.history'), text: t('privacy.history.text', { cleanings: t('privacy.cleanings', { count: stored.cleanings }) }), bytes: stored.cleanings ? stored.history : 0 },
  ] as const)
  return (
    <SettingsPage at="privacy" text={t('privacy.text')}>
      {problem && <ProblemNote problem={problem} />}
      <h2>{t('privacy.stored')}</h2>
      {!lines ? <Loading title={t('privacy.measuring')} /> : (
        <Table name={t('privacy.stored')} columns={[{ text: t('preview.what') }, { text: t('privacy.contains') }, { text: t('files.size'), look: 'num' }, { text: <span className="vh">{t('dashboard.action')}</span>, look: 'num' }]}>
          {lines.map((l) => (
            <tr key={l.what}><th scope="row">{l.title}</th><td className="sub">{l.text}</td><td className="num">{l.bytes ? size(l.bytes) : t('privacy.nothing')}</td><td className="num">{l.bytes > 0 && <Button look="quiet" name={`${t('privacy.delete')} ${l.title}`} onClick={() => setAsking(l.what)}>{t('privacy.delete')}</Button>}</td></tr>
          ))}
        </Table>
      )}
      <div className="btns gap"><Button onClick={() => void report()}>{t('privacy.report')}</Button></div>
      <p role="status" className="sub">{saved && t('report.saved')}</p>
      <h2 className="gap">{t('privacy.connections')}</h2>
      <Line title={t('privacy.updates')} text={t('privacy.updates.text')}>{(about) => <Browser page="releases" about={about} onProblem={setProblem}>{t('privacy.updates.act')}</Browser>}</Line>
      <Line title={t('privacy.statistics')} text={t('privacy.statistics.text')}>{() => <b>{t('privacy.none')}</b>}</Line>
      <h2 className="gap">{t('privacy.logs')}</h2>
      <Line title={t('privacy.logs.title')} text={t('privacy.logs.text')}>{(about) => <Button about={about} onClick={() => setLog(true)}>{t('privacy.logs.show')}</Button>}</Line>
      <Line title={t('privacy.logs.keep')} text={t('privacy.logs.keep.text')}>{(about) => <Select hidden label={t('privacy.logs.keep')} about={about} value={settings.log_days ?? '30'} options={[['off', t('privacy.logs.off')], ['7', t('settings.days', { days: 7 })], ['30', t('settings.days', { days: 30 })]]} onChange={(v) => { choose('log_days', v).catch((e: unknown) => setProblem(failure(e))) }} />}</Line>
      {log && <LogSheet onClose={() => setLog(false)} />}
      {asking && (
        <Ask question={t(asking === 'scan' ? 'privacy.ask.scan' : 'privacy.ask.history')} look="danger" act={t('privacy.delete')} acting={t('privacy.delete')} onNo={() => setAsking(null)} onYes={() => forget(asking)}>
          <p>{asking === 'scan' ? t('privacy.ask.scan.text') : t('privacy.ask.history.text', { files: t('files', { count: stored?.can_return ?? 0 }) })}</p>
        </Ask>
      )}
    </SettingsPage>
  )
}

export function Access() {
  const [all, setAll] = useState<Place[] | null>(null)
  const [problem, setProblem] = useState<Failure | null>(null)
  useEffect(() => {
    call('get_access').then(setAll, (e: unknown) => setProblem(failure(e)))
  }, [])
  const again = async () => {
    setAll(null)
    try {
      setAll(await call('get_access'))
    } catch (e) {
      setProblem(failure(e))
    }
  }
  const { overview } = useApp()
  return (
    <SettingsPage at="access" text={t('access.text')} act={<Button onClick={() => void again()}>{t('access.again')}</Button>}>
      <Note><Rich text={t(overview?.administrator ? 'administrator' : 'access.rights')} /></Note>
      {problem && <ProblemNote problem={problem} />}
      {!all && !problem && <Loading title={t('access.checking')} />}
      {all && (
        <>
          {overview?.system === 'macos' && overview.mode !== 'practice' && all.some((p) => p.state !== 'open') && (
            <Note action={<Button onClick={() => void call('open_privacy_settings').catch((e: unknown) => setProblem(failure(e)))}>{t('access.mac.act')}</Button>}>{t('access.mac')}</Note>
          )}
          {all.every((p) => p.state === 'open') && <p className="field mark safe"><Icon as={CircleCheck} />{t('access.all')}</p>}
          <Table name={t('settings.access')} columns={[{ text: t('access.place') }, { text: t('settings.access') }, { text: t('access.means'), look: 'opt' }]}>
            {all.map((p) => (
              <tr key={p.place + p.path}>
                <th scope="row">{t(`access.${p.place}` as 'access.home')}<span className="path">{honest(p.path)}</span></th>
                <td><span className={p.state === 'open' ? 'mark safe' : 'mark lock'}><Icon as={p.state === 'open' ? CircleCheck : Lock} />{t(p.state === 'open' ? 'access.open' : 'access.closed')}</span></td>
                <td className="opt sub">{t(p.state !== 'open' ? 'access.means.closed' : p.place === 'system' ? 'access.means.system' : p.place === 'personal' ? 'access.means.personal' : 'access.means.open')}</td>
              </tr>
            ))}
          </Table>
        </>
      )}
    </SettingsPage>
  )
}

export function About() {
  const [problem, setProblem] = useState<Failure | null>(null)
  const [shown, setShown] = useState(false)
  const { overview } = useApp()
  const drive = overview?.drives.find((d) => d.home)
  const facts = [[t('about.version'), overview?.version ?? ''], [t('about.system'), t(`about.${overview?.system ?? 'linux'}` as 'about.linux')], [t('about.drive'), drive ? `${drive.file_system}, ${size(drive.total)}` : ''], [t('about.practice'), t(`about.${overview?.mode ?? 'practice'}.text`)]] as const
  return (
    <SettingsPage at="about" text={t('about.text')}>
      <div className="field about">
        <img src="/icon.svg" alt="" width="64" height="64" />
        <div><h2>PhClean {overview?.version}</h2><p className="sub">{t('about.license')}</p><p className="sub">Copyright 2026 Proghive</p></div>
      </div>
      <dl className="facts">{facts.map(([k, v]) => <div key={k} className="contents"><dt>{k}</dt><dd>{v}</dd></div>)}</dl>
      {problem && <ProblemNote problem={problem} />}
      <h2 className="gap">{t('about.pages')}</h2>
      <p className="sub">{t('about.pages.text')}</p>
      <p className="path select">https://github.com/jahidmunshi99/PhClean</p>
      <div className="btns gap">
        <Browser page="releases" onProblem={setProblem}>{t('about.releases')}</Browser>
        <Browser page="source" onProblem={setProblem}>{t('about.source')}</Browser>
        <Browser page="problems" onProblem={setProblem}>{t('about.problems')}</Browser>
      </div>
      <h2 className="gap">{t('about.licenses')}</h2>
      <p className="sub">{t('about.licenses.text')}</p>
      <div className="btns gap"><Button onClick={() => setShown(true)}>{t('about.licenses.show')}</Button></div>
      {shown && <Licenses onClose={() => setShown(false)} />}
      <div className="btns gap"><Button look="quiet" onClick={() => go({ page: 'welcome' })}>{t('about.welcome')}</Button></div>
    </SettingsPage>
  )
}
