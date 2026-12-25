import { useSyncExternalStore } from 'react'
import type * as T from './engine/types'

export type PageName =
  | 'dashboard' | 'quick' | 'scanning' | 'found'
  | 'junk' | 'caches' | 'files'
  | 'preview' | 'plan-files' | 'cleaning' | 'result'
  | 'history' | 'run-files'
  | 'deep' | 'duplicates' | 'copies'
  | 'storage' | 'map' | 'large'
  | 'trash'
  | 'settings' | 'exclusions' | 'privacy' | 'access' | 'about'
  | 'welcome' | 'setup' | 'recovery'

/** A page with the one thing it shows, such as a row of the scan or a past cleaning. */
export type Place = { page: PageName; row?: number; run?: string; kind?: string }

export type State = {
  place: Place
  overview: T.Overview | null
  job: T.Job | null
  /** What the last quick scan found. */
  found: T.Candidates | null
  /** Ticked rows, and single files that were left out of them, with their size. */
  picked: ReadonlySet<number>
  without: ReadonlyMap<number, ReadonlyMap<number, number>>
  /** Copies to remove, with their size, and the copy to keep in groups where the user chose another one. */
  copies: ReadonlyMap<number, number>
  keep: ReadonlyMap<number, number>
  large: ReadonlyMap<number, number>
  settings: T.Settings['values']
  /** The tool that the preview is about. */
  tool: T.Tool
  plan: T.Plan | null
  planUntil: number
  /** The Trash did not take the files. The user may now set them aside instead. */
  trashRefused: boolean
  /** Something went wrong outside of a page. */
  problem: T.Failure | null
  /** A job ended while the user was on another page. */
  ended: T.Job | null
}

let state: State = {
  place: { page: 'dashboard' },
  overview: null,
  job: null,
  found: null,
  picked: new Set(),
  without: new Map(),
  copies: new Map(),
  keep: new Map(),
  large: new Map(),
  settings: {},
  tool: 'rules',
  plan: null,
  planUntil: 0,
  trashRefused: false,
  problem: null,
  ended: null,
}
const listeners = new Set<() => void>()

export const get = () => state

export function set(change: Partial<State>) {
  state = { ...state, ...change }
  for (const l of listeners) l()
}

function subscribe(listener: () => void) {
  listeners.add(listener)
  return () => {
    listeners.delete(listener)
  }
}

export const useApp = () => useSyncExternalStore(subscribe, get)

export const isBusy = (job: T.Job | null) => job !== null && ['running', 'paused', 'stopping'].includes(job.state)
