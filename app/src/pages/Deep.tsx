import { Plus } from 'lucide-react'
import { useEffect, useState } from 'react'
import { back, go, lastDeep, startScan } from '../actions'
import { call, failure } from '../engine/call'
import type { Failure, ScanPlace } from '../engine/types'
import { honest } from '../format'
import { Button, Head, Icon, Page, ProblemNote } from '../parts/basics'
import { isBusy, useApp } from '../state'
import { t } from '../text'
import { copySizes, depths } from '../text/names'

export function Deep() {
  const { job, settings } = useApp()
  const [places, setPlaces] = useState<ScanPlace[]>([])
  const [chosen, setChosen] = useState<number[]>(lastDeep?.places ?? [])
  const [copies, setCopies] = useState(lastDeep?.duplicates ?? false)
  const [starting, setStarting] = useState(false)
  const [problem, setProblem] = useState<Failure | null>(null)
  const [excluded, setExcluded] = useState(0)
  const failed = (e: unknown) => {
    setProblem(failure(e))
    setStarting(false)
  }
  useEffect(() => {
    const say = (e: unknown) => setProblem(failure(e))
    call('get_places').then((all) => {
      setPlaces(all)
      if (!lastDeep) setChosen(all.filter((p) => p.usual).map((p) => p.id))
    }, say)
    call('get_exclusions').then((all) => setExcluded(all.length), say)
  }, [])

  const add = async () => {
    setProblem(null)
    try {
      const now = await call('choose_folder')
      setPlaces(now)
      const added = now.slice(places.length).map((p) => p.id)
      setChosen((old) => [...old, ...added])
      if (added.length) requestAnimationFrame(() => document.getElementById(`place-${added[0]}`)?.focus())
    } catch (e) {
      failed(e)
    }
  }
  const start = () => {
    setStarting(true)
    startScan({ kind: 'deep', groups: [], places: chosen, duplicates: copies }).catch(failed)
  }
  const busy = isBusy(job)
  return (
    <Page
      head={<Head title={t('job.deep')} text={t('deep.text')} />}
      bar={
        <>
          <p className="say sub">{busy ? t('problem.BUSY.text') : chosen.length ? t('quick.nothing') : t('deep.choose')}</p>
          <Button onClick={() => back({ page: 'dashboard' })}>{t('cancel')}</Button>
          <Button look="primary" onClick={start} disabled={busy || starting || chosen.length === 0}>{starting ? t('quick.starting') : t('deep.start')}</Button>
        </>
      }
    >
      {problem && <ProblemNote problem={problem} />}
      <div className="cols">
        <section>
          <fieldset>
            <legend><h2>{t('deep.where')}</h2></legend>
            {places.map((p) => (
              <label className="choice" key={p.id}>
                <input id={`place-${p.id}`} type="checkbox" checked={chosen.includes(p.id)} aria-describedby={`path-${p.id}`} onChange={(e) => setChosen(e.target.checked ? [...chosen, p.id] : chosen.filter((c) => c !== p.id))} />
                <b>{t(p.kind === 'home' ? 'deep.home' : p.kind === 'drive' ? 'deep.drive' : 'deep.folder')}</b>
                <span id={`path-${p.id}`} className="path">{honest(p.path)}</span>
              </label>
            ))}
          </fieldset>
          <div className="btns gap"><Button onClick={() => void add()}><Icon as={Plus} />{t('deep.add')}</Button></div>
          <fieldset>
            <legend><h2 className="gap">{t('quick.what')}</h2></legend>
            <label className="choice off"><input type="checkbox" checked disabled aria-describedby="deep-map" /><b>{t('deep.map')}</b><span id="deep-map">{t('deep.map.text')}</span></label>
            <label className="choice"><input type="checkbox" checked={copies} aria-describedby="deep-copies" onChange={(e) => setCopies(e.target.checked)} /><b>{t('deep.copies')}</b><span id="deep-copies">{t('deep.copies.text')}</span></label>
          </fieldset>
        </section>
        <section>
          <h2>{t('deep.limits')}</h2>
          <dl className="facts wide">
            <div><dt>{t('settings.copies')}</dt><dd>{(copySizes.find(([bytes]) => bytes === settings.duplicate_min_size) ?? copySizes[0])?.[1]}</dd></div>
            <div><dt>{t('settings.depth')}</dt><dd>{depths().find(([n]) => n === (settings.scan_depth ?? 'all'))?.[1] ?? settings.scan_depth}</dd></div>
            <div><dt>{t('deep.excluded')}</dt><dd>{excluded}</dd></div>
          </dl>
          <Button look="quiet" id="exclusions" onClick={() => go({ page: 'exclusions' })}>{t('deep.excluded.show')}</Button>
          <p className="sub gap">{t('deep.cloud')}</p>
        </section>
      </div>
    </Page>
  )
}
