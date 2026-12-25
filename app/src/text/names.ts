import type { Drive } from '../engine/types'
import { honest } from '../format'
import { t } from '.'

/** "Drive C" on Windows, "Your system drive" for the root of the others, and the path for the rest. */
export function driveName({ name }: Drive): string {
  const letter = /^([A-Z]):/i.exec(name)?.[1]
  if (letter) return t('drive.letter', { letter: letter.toUpperCase() })
  return name === '/' ? t('drive.system') : honest(name)
}
