import { type ReactNode, useEffect, useId, useRef } from 'react'
import { t } from '../text'
import { Button } from './basics'

/** A window over the page that only shows something. */
export function Sheet({ title, children, onClose }: { title: string; children: ReactNode; onClose: () => void }) {
  const id = useId()
  const dialog = useRef<HTMLDialogElement>(null)
  const heading = useRef<HTMLHeadingElement>(null)
  useEffect(() => {
    const el = dialog.current
    const before = document.activeElement
    el?.showModal()
    heading.current?.focus()
    return () => {
      el?.close()
      if (before instanceof HTMLElement) before.focus()
    }
  }, [])
  return (
    <dialog ref={dialog} className="dialog" aria-labelledby={id} onCancel={(e) => { e.preventDefault(); onClose() }}>
      <h2 id={id} ref={heading} tabIndex={-1}>{title}</h2>
      <div className="gap">{children}</div>
      <div className="btns"><Button onClick={onClose}>{t('close')}</Button></div>
    </dialog>
  )
}
