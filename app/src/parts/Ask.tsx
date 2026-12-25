import { type ReactNode, useEffect, useId, useRef, useState } from 'react'
import { t } from '../text'
import { Button } from './basics'

type Props = {
  question: string
  children: ReactNode
  act: string
  acting: string
  onYes: () => Promise<void>
  onNo: () => void
  look?: 'primary' | 'danger'
  /** Instead of "Cancel", where that could be misunderstood. */
  no?: string
}

/**
 * A question that needs a clear answer. The focus starts on the question, so Enter does nothing. The button works half a
 * second after opening, so the second half of a double click does nothing. It works only once.
 */
export function Ask({ question, children, act, acting, onYes, onNo, look = 'primary', no = t('cancel') }: Props) {
  const id = useId()
  const dialog = useRef<HTMLDialogElement>(null)
  const title = useRef<HTMLHeadingElement>(null)
  const [ready, setReady] = useState(false)
  const [going, setGoing] = useState(false)
  const once = useRef(false)

  useEffect(() => {
    const el = dialog.current
    const before = document.activeElement
    el?.showModal()
    title.current?.focus()
    const timer = setTimeout(() => setReady(true), 500)
    return () => {
      clearTimeout(timer)
      el?.close()
      if (before instanceof HTMLElement) before.focus()
    }
  }, [])

  const yes = () => {
    if (!ready || once.current) return
    once.current = true
    setGoing(true)
    void onYes()
  }

  return (
    <dialog
      ref={dialog}
      className="dialog"
      role="alertdialog"
      aria-labelledby={`${id}q`}
      aria-describedby={`${id}t`}
      onCancel={(e) => {
        e.preventDefault()
        if (!going) onNo()
      }}
    >
      <h2 id={`${id}q`} ref={title} tabIndex={-1}>{question}</h2>
      <div id={`${id}t`}>{children}</div>
      <div className="btns">
        <Button onClick={onNo} disabled={going}>{no}</Button>
        <Button onClick={yes} look={look} disabled={!ready || going}>{going ? acting : act}</Button>
      </div>
    </dialog>
  )
}
