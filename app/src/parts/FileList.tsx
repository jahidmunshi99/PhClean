import { useVirtualizer } from '@tanstack/react-virtual'
import { Search } from 'lucide-react'
import { type ReactNode, useCallback, useEffect, useRef, useState } from 'react'
import { failure } from '../engine/call'
import type { Failure, FileLine, Page } from '../engine/types'
import { day, honest, size } from '../format'
import { t } from '../text'
import { Empty, Loading, Note, problemText } from './basics'

const STEP = 200
const ROW = 52

type Props = {
  name: string
  /** Asks the engine for one part of the list. Must stay the same function while the list is the same. */
  load: (search: string, offset: number, limit: number) => Promise<Page>
  third: { title: string; cell: (line: FileLine) => ReactNode }
  tick?: { on: (line: FileLine) => boolean; set: (line: FileLine, on: boolean) => void; can: (line: FileLine) => boolean; name?: (line: FileLine) => string }
  /** Buttons at the end of each line. */
  act?: (line: FileLine) => ReactNode
  tools?: ReactNode
  searchable?: boolean
  /** Shown when the list is empty without a search. */
  empty?: ReactNode
}

/** A list of files of any length. Only the visible lines exist, and only the visible parts are asked for. */
export function FileList({ name, load, third, tick, act, tools, searchable = true, empty }: Props) {
  const [search, setSearch] = useState('')
  const [asked, setAsked] = useState('')
  const [total, setTotal] = useState<number | null>(null)
  const [lines, setLines] = useState<ReadonlyMap<number, FileLine>>(new Map())
  const [problem, setProblem] = useState<Failure | null>(null)
  const parts = useRef(new Set<number>())
  const turn = useRef(0)
  const box = useRef<HTMLDivElement>(null)

  useEffect(() => {
    const timer = setTimeout(() => setAsked(search), 200)
    return () => clearTimeout(timer)
  }, [search])

  const get = useCallback(
    (part: number) => {
      if (parts.current.has(part)) return
      parts.current.add(part)
      const mine = turn.current
      load(asked, part * STEP, STEP).then(
        (page) => {
          if (mine !== turn.current) return
          setTotal(page.total)
          setLines((old) => new Map([...old, ...page.lines.map((l, n) => [part * STEP + n, l] as const)]))
        },
        (e: unknown) => setProblem(failure(e)),
      )
    },
    [asked, load],
  )

  useEffect(() => {
    turn.current++
    parts.current.clear()
    setLines(new Map())
    get(0)
  }, [get])

  const list = useVirtualizer({ count: total ?? 0, getScrollElement: () => box.current, estimateSize: () => ROW, overscan: 8 })
  const seen = list.getVirtualItems()
  const from = Math.floor((seen[0]?.index ?? 0) / STEP)
  const to = Math.floor((seen.at(-1)?.index ?? 0) / STEP)
  useEffect(() => {
    if (total === null) return
    for (let part = from; part <= to; part++) get(part)
  }, [from, to, total, get])

  const look = `line${tick ? ' tick' : ''}${act ? ' act' : ''}`
  if (problem) {
    const text = problemText(problem)
    return <Note kind="err"><b>{text.title}.</b> {text.text}</Note>
  }
  return (
    <div className="filelist">
      {(searchable || tools) && <div className="tools">
        {tools}
        {searchable && <label className="field">
          <Search className="i" aria-hidden="true" />
          <span className="vh">{t('files.search')}</span>
          <input type="search" data-search placeholder={t('files.search')} value={search} onChange={(e) => setSearch(e.target.value)} />
        </label>}
      </div>}
      <p className="vh" role="status">{total === null ? '' : t('files', { count: total })}</p>
      {total === null && <Loading title={t('files.loading')} />}
      {total === 0 && !asked && empty}
      {total === 0 && (asked || !empty) && <Empty icon={Search} title={t('files.none')} text={t('files.none.text')} />}
      {total !== null && total > 0 && (
        <div className="lines" ref={box} role="table" aria-label={name} aria-rowcount={total + 1} tabIndex={0}>
          <div role="rowgroup" className="line top-line">
            <div role="row" aria-rowindex={1} className={look}>
              {tick && <span role="columnheader"><span className="vh">{t('files.take', { name: '' })}</span></span>}
              <span role="columnheader">{t('files.name')}</span>
              <span role="columnheader" className="opt">{third.title}</span>
              <span role="columnheader" className="num opt">{t('files.used')}</span>
              <span role="columnheader" className="num">{t('files.size')}</span>
              {act && <span role="columnheader"><span className="vh">{t('dashboard.action')}</span></span>}
            </div>
          </div>
          <div role="rowgroup" style={{ height: list.getTotalSize(), position: 'relative' }}>
            {seen.map((v) => {
              const line = lines.get(v.index)
              return (
                <div key={v.key} role="row" aria-rowindex={v.index + 2} className={`${look} at`} style={{ transform: `translateY(${v.start}px)` }}>
                  {tick && (
                    <span role="cell">
                      {line && (
                        <input type="checkbox" aria-label={tick.name?.(line) ?? t('files.take', { name: honest(line.name) })} checked={tick.on(line)} disabled={!tick.can(line)} onChange={(e) => tick.set(line, e.target.checked)} />
                      )}
                    </span>
                  )}
                  <span role="cell" className="cut">
                    <b>{line ? honest(line.name) : '…'}</b>
                    <span className="path" title={line ? honest(line.folder) : undefined}>{line && honest(line.folder)}</span>
                  </span>
                  <span role="cell" className="opt">{line && third.cell(line)}</span>
                  <span role="cell" className="num opt sub">{line && day(line.modified)}</span>
                  <span role="cell" className="num"><b>{line && size(line.bytes)}</b></span>
                  {act && <span role="cell" className="acts">{line && act(line)}</span>}
                </div>
              )
            })}
          </div>
        </div>
      )}
    </div>
  )
}
