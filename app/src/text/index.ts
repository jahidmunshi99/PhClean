import i18next from 'i18next'
import { en } from './en'

const systems: Record<string, { bin: string; os: string }> = {
  windows: { bin: 'Recycle Bin', os: 'Windows' },
  macos: { bin: 'Trash', os: 'macOS' },
  linux: { bin: 'Trash', os: 'Linux' },
}

void i18next.init({
  lng: 'en',
  resources: { en: { translation: en } },
  interpolation: { escapeValue: false, defaultVariables: { bin: 'Trash', os: '' } },
  initAsync: false,
})

/** The words for the Trash and the system differ on each system. */
export function nameSystem(system: string) {
  const names = systems[system]
  if (names) i18next.options.interpolation = { ...i18next.options.interpolation, defaultVariables: names }
}

export const systemNames = () => (i18next.options.interpolation?.defaultVariables ?? systems.linux) as { bin: string; os: string }

type Values = Record<string, string | number>
type Forms = '_one' | '_other'
type Base<K> = K extends `${infer B}${Forms}` ? B : K
export type Key = Base<keyof typeof en>

/** One text in the language of the user. `count` picks singular or plural. */
export const t = (key: Key, values?: Values): string => i18next.t(key, { ...systemNames(), ...values })

export const has = (key: string): key is Key => i18next.exists(key)
