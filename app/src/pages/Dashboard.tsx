import { HardDrive } from 'lucide-react'
import { go } from '../actions'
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
  const drive = homeDrive(app)
  if (!overview || !drive) {
    return <Page head={<Head title={t('nav.dashboard')} />}><Loading title={t('dashboard.loading')} text={t('dashboard.loading.text')} /></Page>
  }
  const others = overview.drives.filter((d) => d !== drive)
  const { last, last_cleaning: cleaning } = overview
  const scan = <Button look="primary" id="quick" onClick={() => go({ page: 'quick' })}>{t('job.quick')}</Button>
  const open = [...new Set(found?.rows.flatMap((r) => r.locked?.name ?? []))]
  const rows = [
    { page: 'junk', bytes: last?.junk, name: t('dashboard.junk'), text: t('dashboard.junk.text') },
    { page: 'caches', bytes: last?.caches, name: t('dashboard.caches'), text: t('dashboard.caches.text') },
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
                    <td className="num">{size(r.bytes ?? 0)}</td>
                    <td className="num">{found && <Button look="quiet" id={r.page} name={`${t('dashboard.open')} ${r.name}`} onClick={() => go({ page: r.page })}>{t('dashboard.open')}</Button>}</td>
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
