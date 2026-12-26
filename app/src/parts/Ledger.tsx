import type { Drive } from '../engine/types'
import { size } from '../format'
import { t } from '../text'
import { driveName } from '../text/names'

export type LedgerPart = { name: string; bytes: number; on: boolean }

type Props = { drive: Drive | undefined; parts?: LedgerPart[]; part?: number; label: string; big?: boolean }

/**
 * The whole disk to scale. Below it, a lens enlarges what this page is about. Numbers are measured, never guessed:
 * the marked part is a piece of the used space.
 */
export function Ledger({ drive, parts = [], part, label, big }: Props) {
  if (!drive || drive.total === 0) return null
  const used = drive.total - drive.free
  const marked = Math.min(used, part ?? parts.filter((p) => p.on).reduce((sum, p) => sum + p.bytes, 0))
  const share = (bytes: number) => `${(bytes / drive.total) * 100}%`
  const at = ((used - marked) / drive.total) * 1000
  const wide = Math.max(4, (marked / drive.total) * 1000)
  const values = { drive: driveName(drive), total: size(drive.total), used: size(used), free: size(drive.free), label, part: size(marked) }
  return (
    <div className={big ? 'ledger big' : 'ledger'}>
      <div className="disk" role="img" aria-label={t('ledger.all', values)}>
        <i className="u" style={{ width: share(used - marked) }} />
        {marked > 0 && <i className="r" style={{ width: share(marked) }} />}
        <i className="f" style={{ width: share(drive.free) }} />
      </div>
      {parts.length > 0 && (
        <>
          <svg className="zoom" viewBox="0 0 1000 18" preserveAspectRatio="none" aria-hidden="true">
            <path d={`M${at} 0H${at + wide}L1000 18H0Z`} />
          </svg>
          <div className="lens" aria-hidden="true">
            {parts.map((p) => <i key={p.name} className={p.on ? 'r' : 'off'} style={{ flexGrow: Math.max(p.bytes, 1) }} />)}
          </div>
        </>
      )}
      <ul className="keys" aria-hidden="true">
        <li><span className="sw u" />{t('ledger.used')} <b>{values.used}</b></li>
        <li><span className="sw r" />{label} <b>{values.part}</b></li>
        <li><span className="sw f" />{t('ledger.free')} <b>{values.free}</b></li>
      </ul>
    </div>
  )
}
