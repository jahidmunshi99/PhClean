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
  get_duplicates: [T.GetDuplicates, T.Duplicates]
  get_copies: [T.GetCopies, T.CopyGroup]
  get_storage: [T.GetScan, T.Storage]
  get_folder: [T.GetFolder, T.FolderView]
  get_largest: [T.GetLargest, T.Page]
  get_preview: [T.ScanItem, T.FilePreview]
  show_in_folder: [T.ScanItem, null]
  choose_folder: [null, T.ScanPlace[]]
  get_trash: [null, T.TrashList]
  restore_from_trash: [T.Items, T.Restored]
  delete_from_trash: [T.Items, T.Deleted]
  get_exclusions: [null, T.Exclusion[]]
  add_exclusion: [T.AddExclusion, T.Exclusion[]]
  remove_exclusion: [T.RemoveExclusion, T.Exclusion[]]
  get_access: [null, T.Access[]]
  open_privacy_settings: [null, null]
  open_page: [T.OpenPage, null]
  get_stored: [null, T.Stored]
  forget_scan: [null, null]
  clear_history: [null, T.Run[]]
  get_log: [null, T.Log]
  clear_log: [null, T.Log]
  trash_leftovers: [null, number]
  save_report: [T.SaveReport, boolean]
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
