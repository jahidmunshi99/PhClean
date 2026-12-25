import type { Page } from '@playwright/test'
import { expect } from './computer'

export const title = (page: Page) => page.getByRole('heading', { level: 1 })

/** Opens PhClean for the first time and skips the setup. */
export async function open(page: Page) {
  await page.goto('/')
  await page.getByRole('button', { name: 'Skip setup' }).click()
  await expect(title(page)).toContainText('free')
}

export async function deepScan(page: Page) {
  await page.getByRole('link', { name: 'Dashboard' }).click()
  await page.getByRole('button', { name: 'Deep scan' }).click()
  await page.getByRole('checkbox', { name: 'Duplicates' }).check()
  await page.getByRole('button', { name: 'Start deep scan' }).click()
  await expect(title(page)).toContainText('in extra copies', { timeout: 20_000 })
}

export async function tabTo(page: Page, name: RegExp) {
  for (let n = 0; n < 80; n++) {
    await page.keyboard.press('Tab')
    const at = await page.evaluate(() => {
      const el = document.activeElement as HTMLInputElement | null
      return el?.getAttribute('aria-label') ?? el?.labels?.[0]?.innerText ?? el?.innerText ?? ''
    })
    if (name.test(at)) return
  }
  throw new Error(`Tab does not reach ${name}`)
}
