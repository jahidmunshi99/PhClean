import AxeBuilder from '@axe-core/playwright'
import { type Page, test as base, expect } from '@playwright/test'
import { spawn } from 'node:child_process'
import { createInterface } from 'node:readline'
import { fileURLToPath } from 'node:url'

const program = fileURLToPath(new URL(`../../target/checked/examples/bridge${process.platform === 'win32' ? '.exe' : ''}`, import.meta.url))

export type Answer = { ok?: unknown; err?: { code: string } }
export type Computer = {
  ask: (name: string, args?: unknown) => Promise<Answer>
  /** The next answers of a command come from the test and not from the engine. */
  pretend: (name: string, answer: (real: () => Promise<Answer>) => Answer | Promise<Answer>) => void
}

/** One practice computer for each test. `share` is the part of its files that exists: 1 is all, 20 is every 20th. */
export const test = base.extend<{ share: number; computer: Computer }>({
  share: [20, { option: true }],
  computer: async ({ share, page }, use) => {
    const engine = spawn(program, [String(share)], { stdio: ['pipe', 'pipe', 'inherit'] })
    const waiting: ((a: Answer) => void)[] = []
    createInterface({ input: engine.stdout }).on('line', (line) => waiting.shift()?.(JSON.parse(line) as Answer))
    const ask = (name: string, args: unknown = null) =>
      new Promise<Answer>((done) => {
        waiting.push(done)
        engine.stdin.write(`${JSON.stringify({ name, args })}\n`)
      })
    const pretended = new Map<string, Parameters<Computer['pretend']>[1]>()
    await page.exposeFunction('__engine', (name: string, args: unknown) => {
      const real = () => ask(name, args)
      return pretended.get(name)?.(real) ?? real()
    })
    await page.addInitScript(() => {
      const w = window as unknown as { __engine: (n: string, a: unknown) => Promise<{ ok: unknown; err?: unknown }>; __TAURI_INTERNALS__: unknown }
      w.__TAURI_INTERNALS__ = {
        invoke: async (name: string, { args }: { args: unknown }) => {
          const answer = await w.__engine(name, args)
          if (answer.err) throw answer.err
          return answer.ok
        },
      }
    })
    const errors: string[] = []
    page.on('pageerror', (e) => errors.push(e.message))
    page.on('console', (m) => m.type() === 'error' && errors.push(m.text()))
    await use({ ask, pretend: (name, answer) => pretended.set(name, answer) })
    engine.stdin.end()
    await new Promise((done) => engine.once('exit', done))
    expect(errors).toEqual([])
  },
})
export { expect }

const rules = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice']

/** The automatic part of the accessibility checks, in both looks and in the smallest window. */
export async function check(page: Page, name: string) {
  for (const colorScheme of ['light', 'dark'] as const) {
    await page.emulateMedia({ colorScheme })
    for (const size of [{ width: 1200, height: 800 }, { width: 800, height: 560 }]) {
      await page.setViewportSize(size)
      const { violations } = await new AxeBuilder({ page }).withTags(rules).analyze()
      const found = violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`)
      expect(found, `${name}, ${colorScheme}, ${size.width} px`).toEqual([])
      const wide = await page.evaluate(() => document.documentElement.scrollWidth > innerWidth || (document.querySelector('.scroll')?.scrollWidth ?? 0) > (document.querySelector('.scroll')?.clientWidth ?? 0) + 1)
      expect(wide, `${name} scrolls sideways at ${size.width} px`).toBe(false)
      if (process.env.PICTURES) await page.screenshot({ path: `${process.env.PICTURES}/${name}-${colorScheme}-${size.width}.png` })
    }
  }
  await page.setViewportSize({ width: 1200, height: 800 })
  await page.emulateMedia({ colorScheme: 'light' })
}
