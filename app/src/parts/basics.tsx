import type { LucideIcon } from 'lucide-react'
import { CircleCheck, Eye, Info, LoaderCircle, Lock, Pause, TriangleAlert, CircleX } from 'lucide-react'
import { type ReactNode, useEffect, useRef } from 'react'
import { takeFocus } from '../actions'
import type { Failure, Row, Why } from '../engine/types'
import { has, t } from '../text'

export const Icon = ({ as: As }: { as: LucideIcon }) => <As className="i" aria-hidden="true" />

/** Texts mark a few words with <b>. Nothing else is allowed, so no HTML can get in. */
export const Rich = ({ text }: { text: string }) =>
  text.split(/<b>(.*?)<\/b>/).map((part, n) => (n % 2 ? <b key={part}>{part}</b> : part))

/** The title of a page. It gets the focus when the page opens, or the control that was used there before. */
export function Head({ title, text, children }: { title: string; text?: string; children?: ReactNode }) {
  const h1 = useRef<HTMLHeadingElement>(null)
  useEffect(() => {
    ;(takeFocus() ?? h1.current)?.focus()
  }, [])
  useEffect(() => {
    // The list came after the title. Do not take the focus from where the user already went.
    if (document.activeElement === h1.current) takeFocus()?.focus()
  })
  useEffect(() => {
    document.title = `${title} - PhClean`
  }, [title])
  return (
    <div className="top">
      <div>
        <h1 ref={h1} tabIndex={-1}>{title}</h1>
        {text && <p className="sub">{text}</p>}
      </div>
      {children && <div className="btns">{children}</div>}
    </div>
  )
}

/** One page: header, content that scrolls, and the bar with the next step. */
export function Page({ head, children, bar }: { head: ReactNode; children: ReactNode; bar?: ReactNode }) {
  return (
    <main className="main">
      <header className="head">{head}</header>
      <div className="scroll" role="region" aria-label={t('content')} tabIndex={0}>{children}</div>
      {bar ? <div className="bar" data-area="bar">{bar}</div> : <div />}
    </main>
  )
}

type ButtonProps = {
  children: ReactNode
  onClick: () => void
  look?: 'primary' | 'quiet' | 'danger'
  disabled?: boolean
  name?: string
  about?: string
  /** Finds this button again when the user comes back to the page. */
  id?: string
}

export const Button = ({ children, onClick, look, disabled, name, about, id }: ButtonProps) => (
  <button type="button" className={`btn ${look ?? ''}`} onClick={onClick} disabled={disabled} aria-label={name} aria-describedby={about} data-key={id}>
    {children}
  </button>
)

const noteIcons = { info: Info, warn: TriangleAlert, err: CircleX }
export const Note = ({ kind = 'info', children, action }: { kind?: keyof typeof noteIcons; children: ReactNode; action?: ReactNode }) => (
  <div className={`note ${kind}`} role={kind === 'err' ? 'alert' : undefined}>
    <Icon as={noteIcons[kind]} />
    <div>{children}</div>
    {action}
  </div>
)

/** Empty, loading and failed pages: what it is, what it means, what to do. */
export const Empty = ({ icon, title, text, children }: { icon: LucideIcon; title: string; text?: string; children?: ReactNode }) => (
  <div className="state">
    <Icon as={icon} />
    <h2>{title}</h2>
    {text && <p className="sub">{text}</p>}
    {children && <div className="btns">{children}</div>}
  </div>
)

export const Loading = ({ title, text }: { title: string; text?: string }) => (
  <div role="status"><Empty icon={LoaderCircle} title={title} text={text} /></div>
)

const markLooks = {
  safe: ['safe', CircleCheck],
  review: ['review', Eye],
  restricted: ['lock', Lock],
  protected: ['lock', Lock],
  open: ['lock', Pause],
} as const
type MarkKind = keyof typeof markLooks

export const kindOf = (row: Pick<Row, 'class' | 'locked'>): MarkKind => {
  if (row.locked?.code === 'IN_USE') return 'open'
  if (row.locked) return 'restricted'
  return row.class in markLooks ? (row.class as MarkKind) : 'protected'
}

export const Mark = ({ kind }: { kind: MarkKind }) => {
  const [look, icon] = markLooks[kind]
  return <span className={`mark ${look}`}><Icon as={icon} />{t(`class.${kind}`)}</span>
}

export function whyText(why: Why): string {
  if (why.name) return t('why.IN_USE.by', { name: why.name })
  for (const key of [`why.${why.reason}`, `why.${why.code}`]) if (has(key)) return t(key)
  return t('why.other', { code: why.code })
}

export const problemText = ({ code }: Failure) => ({
  title: has(`problem.${code}`) ? t(`problem.${code}` as 'problem.BUSY') : t('problem.other'),
  text: has(`problem.${code}.text`) ? t(`problem.${code}.text` as 'problem.BUSY.text') : t('problem.other.text', { code }),
})

export const Progress = ({ label, value, max }: { label: string; value: number; max: number }) => (
  <div className="prog" role="progressbar" aria-label={label} aria-valuemin={0} aria-valuemax={max} aria-valuenow={value}>
    <i style={{ width: `${max ? (value / max) * 100 : 0}%` }} />
  </div>
)

/** Fixed columns with a real header. `opt` columns hide in small windows. */
export type Column = { text: ReactNode; look?: string }
export const Table = ({ name, columns, children }: { name: string; columns: Column[]; children: ReactNode }) => (
  <div className="tw">
    <table className="t" aria-label={name}>
      <thead>
        <tr>{columns.map((c, n) => <th key={n} scope="col" className={c.look}>{c.text}</th>)}</tr>
      </thead>
      <tbody>{children}</tbody>
    </table>
  </div>
)

export const ProblemNote = ({ problem }: { problem: Failure }) => {
  const p = problemText(problem)
  return <Note kind="err"><b>{p.title}.</b> {p.text}</Note>
}

type SelectProps = { label: string; value: string; onChange: (value: string) => void; options: (readonly [string, string])[]; hidden?: boolean; about?: string }
export const Select = ({ label, value, onChange, options, hidden, about }: SelectProps) => (
  <label className="field">
    <span className={hidden ? 'vh' : undefined}>{label}</span>
    <select value={value} aria-describedby={about} onChange={(e) => onChange(e.target.value)}>
      {options.map(([key, text]) => <option key={key} value={key}>{text}</option>)}
    </select>
  </label>
)
