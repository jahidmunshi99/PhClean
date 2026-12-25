import { invoke } from '@tauri-apps/api/core'
import type * as T from './types'

/** Every command with its input and its answer. The engine refuses all others. */
type Commands = {
  get_overview: [null, T.Overview]
  get_places: [null, T.ScanPlace[]]
  start_scan: [T.StartScan, T.Job]
  get_job: [null, T.Job | null]
  pause_job: [null, T.Job | null]
  resume_job: [null, T.Job | null]
  cancel_job: [null, T.Job | null]
  get_candidates: [null, T.Candidates | null]
  get_files: [T.GetFiles, T.Page]
  create_plan: [T.CreatePlan, T.Plan]
  get_plan: [T.GetPlan, T.Page]
  execute_plan: [T.ExecutePlan, T.Job]
  get_history: [null, T.Run[]]
  get_run: [T.GetRun, T.Run]
  get_run_files: [T.GetRunFiles, T.Page]
  restore_items: [T.RestoreItems, T.Restored]
  resolve_recovery: [T.ResolveRecovery, T.Run]
  get_settings: [null, T.Settings]
  set_setting: [T.SetSetting, T.Settings]
  close_app: [null, null]
}

type Rest<K extends keyof Commands> = Commands[K][0] extends null ? [] : [args: Commands[K][0]]

/** Asks the engine. A refusal is thrown as a `Failure`. */
export function call<K extends keyof Commands>(name: K, ...rest: Rest<K>): Promise<Commands[K][1]> {
  return invoke(name, { args: rest[0] ?? null })
}

export function failure(e: unknown): T.Failure {
  if (typeof e === 'object' && e !== null && 'code' in e && typeof e.code === 'string') {
    return { code: e.code, detail: 'detail' in e ? String(e.detail) : '' }
  }
  return { code: 'INTERNAL', detail: String(e) }
}
