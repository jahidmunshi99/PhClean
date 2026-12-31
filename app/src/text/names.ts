import type { Drive } from '../engine/types'
import { honest } from '../format'
import { t } from '.'

/** "Drive C" on Windows, "Your system drive" for the root of the others, and the path for the rest. */
export function driveName({ name }: Drive): string {
  const letter = /^([A-Z]):/i.exec(name)?.[1]
  if (letter) return t('drive.letter', { letter: letter.toUpperCase() })
  return name === '/' ? t('drive.system') : honest(name)
}

/** The smallest size of a duplicate, as the user chooses it. The first one is the usual one. */
/** How many folders inside each other a deep scan opens. */
export const depths = (): [string, string][] => [['all', t('settings.depth.all')], ...['3', '5', '10', '20'].map((n): [string, string] => [n, t('settings.depth.levels', { levels: n })])]

export const copySizes: [string, string][] = [[String(1024 * 1024), '1 MB'], [String(10 * 1024 * 1024), '10 MB'], [String(100 * 1024 * 1024), '100 MB']]

const kinds = ['image', 'video', 'audio', 'document', 'archive', 'app', 'code', 'other'] as const

export const kindOptions = (): [string, string][] => [['', t('kind.all')], ...kinds.map((k): [string, string] => [k, t(`kind.${k}`)])]
