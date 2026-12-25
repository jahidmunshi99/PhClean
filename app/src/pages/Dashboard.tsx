import { HardDrive } from 'lucide-react'
import { useEffect, useState } from 'react'
import { go } from '../actions'
import { call } from '../engine/call'
import type { TrashList } from '../engine/types'
import { duration, number, size, when } from '../format'
import { Button, Empty, Head, Loading, Page, Table } from '../parts/basics'
import { Ledger } from '../parts/Ledger'
import { type State, useApp } from '../state'
import { t } from '../text'
import { driveName } from '../text/names'

export const homeDrive = (app: State) => app.overview?.drives.find((d) => d.home) ?? app.overview?.drives[0]

export function Dashboard() {
  const app = useApp()
  const { overview, found } = app
  const [trash, setTrash] = useState<TrashList | null>(null)
  useEffect(() => {
    // Without an answer the line stays away. The page of the Trash explains the problem.
    call('get_trash').then(setTrash, () => {})
  }, [])
  const drive = homeDrive(app)
  if (!overview || !drive) {
    return <Page head={<Head title={t('nav.dashboard')} />}><Loading title={t('dashboard.loading')} text={t('dashboard.loading.text')} /></Page>
  }
  const others = overview.drives.filter((d) => d !== drive)
  const { last, last_cleaning: cleaning } = overview
  const scan = <><Button id="deep" onClick={() => go({ page: 'deep' })}>{t('job.deep')}</Button><Button look="primary" id="quick" onClick={() => go({ page: 'quick' })}>{t('job.quick')}</Button></>
  const open = [...new Set(found?.rows.flatMap((r) => r.locked?.name ?? []))]
  const rows = [
    { page: 'junk', bytes: last?.junk ?? 0, name: t('dashboard.junk'), text: t('dashboard.junk.text'), open: found !== null },
    { page: 'caches', bytes: last?.caches ?? 0, name: t('dashboard.caches'), text: t('dashboard.caches.text'), open: found !== null },
    ...(last?.duplicates ? [{ page: 'duplicates' as const, bytes: last.duplicates, name: t('dashboard.copies'), text: t('dashboard.copies.text'), open: overview.deep !== null }] : []),
    ...(overview.deep !== null ? [{ page: 'large' as const, bytes: null, name: t('dashboard.large'), text: t('dashboard.large.text'), open: true }] : []),
    ...(trash?.lines.length ? [{ page: 'trash' as const, bytes: trash.bytes, name: t('trash'), text: t('dashboard.trash.text', { count: trash.lines.length }), open: true }] : []),
  ] as const
  return (
    <Page
      head={
        <>
          <Head title={t('dashboard.title', { drive: driveName(drive), free: size(drive.free) })} text={last ? t('dashboard.last', { when: when(last.finished_at) }) : t('dashboard.never')}>
            {scan}
          </Head>
          <Ledger drive={drive} big label={t('ledger.ready')} part={last ? last.junk + last.caches : 0} />
        </>
      }
    >
      <div className="cols">
        <section>
          {last ? (
            <>
              <h2>{t('dashboard.found')}</h2>
              <Table name={t('dashboard.found')} columns={[{ text: t('dashboard.where') }, { text: t('dashboard.can-free'), look: 'num' }, { text: <span className="vh">{t('dashboard.action')}</span>, look: 'num' }]}>
                {rows.map((r) => (
                  <tr key={r.page}>
                    <th scope="row">{r.name}<span className="path">{r.text}</span></th>
                    <td className="num">{r.bytes === null ? '' : size(r.bytes)}</td>
                    <td className="num">{r.open && <Button look="quiet" id={r.page} name={`${t('dashboard.open')} ${r.name}`} onClick={() => go({ page: r.page })}>{t('dashboard.open')}</Button>}</td>
                  </tr>
                ))}
              </Table>
              {!found && <p className="sub gap">{t('dashboard.old')}</p>}
            </>
          ) : (
            <Empty icon={HardDrive} title={t('dashboard.empty')} text={t('dashboard.empty.text')} />
          )}
        </section>
        <section>
          {(last || others.length > 0) && <h2>{t('dashboard.computer')}</h2>}
          <dl className="facts wide">
            {others.map((d) => (
              <div key={d.id}><dt>{driveName(d)}</dt><dd>{t('dashboard.of', { free: size(d.free), total: size(d.total) })}</dd></div>
            ))}
            {last && <div><dt>{t('dashboard.unreadable')}</dt><dd>{number(last.unknown_folders)}</dd></div>}
            {open.length > 0 && <div><dt>{t('dashboard.open-apps')}</dt><dd>{open.join(', ')}</dd></div>}
          </dl>
          <h2>{t('dashboard.cleaning')}</h2>
          <p className="sub gap">
            {cleaning ? t('dashboard.cleaning.text', { when: when(cleaning.started_at).replace(/^./, (c) => c.toUpperCase()), size: size(cleaning.bytes), files: t('files', { count: cleaning.skipped + cleaning.failed }) }) : t('dashboard.cleaning.none')}
          </p>
          {cleaning && <Button look="quiet" id="history" onClick={() => go({ page: 'history' })}>{t('dashboard.history')}</Button>}
        </section>
      </div>
    </Page>
  )
}

export const lasted = (seconds: number) => duration(Math.max(1, seconds))
