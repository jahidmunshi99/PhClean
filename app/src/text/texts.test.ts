import { readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { expect, test } from 'vitest'
import { has, nameSystem, t } from '.'
import { en } from './en'

const src = join(import.meta.dirname, '..')
const code = readdirSync(src, { recursive: true, encoding: 'utf8' })
  .filter((f) => /\.tsx?$/.test(f) && !/(en|\.test)\.ts$/.test(f))
  .map((f) => readFileSync(join(src, f), 'utf8'))
  .join('\n')

test('no text is left over', () => {
  // Keys such as `why.${code}` are put together. Their beginnings are in the code.
  const made = [...code.matchAll(/`([a-z.-]+\.)\$\{/g)].map((m) => m[1] ?? '')
  const put = [...code.matchAll(/`\$\{[^}]+\}(\.[a-z]+)`/g)].map((m) => m[1] ?? '')
  const unused = Object.keys(en)
    .map((k) => k.replace(/_(one|other)$/, ''))
    .filter((k) => !code.includes(`'${k}'`) && !made.some((m) => k.startsWith(m)) && !put.some((p) => k.endsWith(p)))
  expect([...new Set(unused)]).toEqual([])
})

test('texts keep the rules of the design', () => {
  for (const [key, text] of Object.entries(en)) {
    expect(text, key).not.toMatch(/—|–| {2}|\bplease wait\b|!/i)
    expect(text.replaceAll(/<\/?b>/g, ''), key).not.toMatch(/[<>]/)
    if (key.endsWith('_one')) expect(has(key.replace('_one', '_other')), key).toBe(true)
  }
})

test('the Trash has the name of the system', () => {
  nameSystem('windows')
  expect(t('trash.empty')).toBe('The Recycle Bin is empty')
  nameSystem('macos')
  expect(t('trash.empty')).toBe('The Trash is empty')
  expect(t('files', { count: 1 })).toBe('1 file')
  expect(t('files', { count: 1200 })).toBe('1,200 files')
})
