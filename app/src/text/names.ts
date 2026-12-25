import type { Drive } from '../engine/types'
import { honest } from '../format'
import { t } from '.'

/** "Drive C" on Windows, "Your system drive" for the root of the others, and the path for the rest. */
export function driveName({ name }: Drive): string {
  const letter = /^([A-Z]):/i.exec(name)?.[1]
  if (letter) return t('drive.letter', { letter: letter.toUpperCase() })
  return name === '/' ? t('drive.system') : honest(name)
}

const kinds = ['image', 'video', 'audio', 'document', 'archive', 'app', 'code', 'other'] as const

export const kindOptions = (): [string, string][] => [['', t('kind.all')], ...kinds.map((k): [string, string] => [k, t(`kind.${k}`)])]
