import { afterEach, expect, test } from 'vitest'
import { duration, honest, setUnits, size, when } from './format'

afterEach(() => setUnits('linux'))

test('sizes have three digits and the step of the system', () => {
  expect([0, 1, 999, 1000, 999_499, 999_500, 3_630_000_000].map(size)).toEqual(['0 bytes', '1 byte', '999 bytes', '1.00 KB', '999 KB', '1.00 MB', '3.63 GB'])
  setUnits('windows')
  expect([1023, 1024, 1024 * 1024].map(size)).toEqual(['1023 bytes', '1.00 KB', '1.00 MB'])
})

test('days are named only when they help', () => {
  const now = new Date(2026, 11, 25, 15, 0)
  const at = (...d: [number, number, number, number, number]) => when(new Date(...d).getTime() / 1000, now)
  expect(at(2026, 11, 25, 14, 21)).toBe('today at 14:21')
  expect(at(2026, 11, 18, 9, 12)).toBe('18 December at 09:12')
  expect(at(2025, 11, 18, 9, 12)).toBe('18 December 2025 at 09:12')
})

test('times are rounded', () => {
  expect([1, 59, 60, 150].map(duration)).toEqual(['1 second', '59 seconds', '1 minute', '3 minutes'])
})

test('a name cannot hide its ending', () => {
  expect(honest('invoice\u202Efdp.exe')).toBe('invoice[U+202E]fdp.exe')
  expect(honest('ভাষা ünï.txt')).toBe('ভাষা ünï.txt')
})
