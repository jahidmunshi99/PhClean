import type { Page } from '@playwright/test'
import { check, expect, test } from './computer'
import { open, tabTo, title } from './way'

async function scan(page: Page) {
  if (page.url() === 'about:blank') await open(page)
  else await page.getByRole('link', { name: 'Dashboard' }).click()
  await page.getByRole('button', { name: 'Quick scan' }).click()
  await page.getByLabel('Developer tool caches').check()
  await page.getByRole('button', { name: 'Start quick scan' }).click()
  await expect(title(page)).toContainText(/is ready to clean|can be freed after you check it/)
}

test('from the first look to the cleaning and back, every page passes the accessibility checks', async ({ page, computer }) => {
  test.setTimeout(180_000)
  await open(page)
  await expect(page.getByText('All files here are made up')).toBeVisible()
  await check(page, 'dashboard-first')

  await page.getByRole('button', { name: 'Quick scan' }).click()
  await expect(title(page)).toBeFocused()
  await check(page, 'quick')
  await page.getByLabel('Developer tool caches').check()
  await page.getByRole('button', { name: 'Start quick scan' }).click()
  await expect(title(page)).toContainText(/is ready to clean|can be freed after you check it/)
  await expect(page.getByRole('cell', { name: 'Apps make these again by themselves. Already selected.' })).toBeVisible()
  await check(page, 'found')

  await page.getByRole('button', { name: 'Look: Check first' }).click()
  await page.getByRole('checkbox', { name: /^Temporary files/ }).check()
  await check(page, 'junk')
  await page.getByRole('link', { name: 'Caches' }).click()
  await expect(page.getByRole('checkbox', { name: /Edge/ })).toBeDisabled()
  await expect(page.getByText(/edge is open\. Close it/i)).toBeVisible()
  await page.getByRole('checkbox', { name: 'Everything under Developer tools' }).check()
  await check(page, 'caches')

  await page.getByRole('link', { name: 'Junk' }).click()
  await page.getByRole('button', { name: 'Show files in Temporary files' }).click()
  await check(page, 'files')
  await page.getByRole('checkbox', { name: /^Include/ }).first().uncheck()
  await page.getByRole('button', { name: 'Back to the list' }).click()
  await expect(page.getByRole('button', { name: 'Show files in Temporary files' })).toBeFocused()

  await page.getByRole('button', { name: 'Preview cleaning' }).click()
  await expect(page.getByText('Valid until')).toBeVisible()
  await expect(page.getByRole('radio', { name: 'Delete permanently' })).toBeDisabled()
  await check(page, 'preview')
  await page.getByRole('button', { name: 'Show every file' }).click()
  await page.getByRole('searchbox').fill('npm')
  await expect(page.getByRole('cell').filter({ hasText: 'npm' }).first()).toBeVisible()
  await check(page, 'plan-files')
  await page.getByRole('button', { name: 'Back' }).click()

  await page.getByRole('button', { name: 'Continue' }).click()
  const ask = page.getByRole('alertdialog')
  await expect(ask).toBeVisible()
  await check(page, 'confirm')
  await ask.getByRole('button', { name: /^Move to/ }).click()
  await expect(title(page)).toContainText(/is in the (Trash|Recycle Bin)/)
  await check(page, 'result')

  await page.getByRole('button', { name: 'Put everything back' }).click()
  await expect(page.getByRole('button', { name: 'Put everything back' })).toBeEnabled()
  await check(page, 'history')
  await page.getByRole('button', { name: 'Show files' }).click()
  await check(page, 'run-files')
  await page.getByRole('button', { name: 'Back' }).click()
  await page.getByRole('button', { name: 'Put everything back' }).click()
  await page.getByRole('alertdialog').getByRole('button', { name: 'Put back' }).click()
  await expect(page.getByText(/files are back in their old folders/)).toBeVisible()
  await expect(page.getByRole('button', { name: 'Put everything back' })).toBeDisabled()

  await page.getByRole('link', { name: 'Dashboard' }).click()
  await check(page, 'dashboard')
  const runs = (await computer.ask('get_history')).ok as unknown[]
  expect(runs).toHaveLength(1)
})

test('the whole way works with the keyboard only', async ({ page, computer }) => {
  void computer
  const press = async (...keys: string[]) => {
    for (const k of keys) await page.keyboard.press(k)
  }
  await page.goto('/')
  await expect(title(page)).toBeFocused()
  await tabTo(page, /^Skip setup/)
  await press('Enter')
  await expect(title(page)).toContainText('free')
  await tabTo(page, /^Quick scan/)
  await press('Enter')
  await expect(title(page)).toBeFocused()
  await press('Enter')
  await expect(title(page), 'Enter on a title does nothing').toHaveText('Quick scan')
  await tabTo(page, /^Start quick scan/)
  await press('Enter')
  await expect(title(page)).toContainText(/is ready to clean|can be freed after you check it/)
  await press('Control+2')
  await expect(title(page)).toHaveText('Clean up')
  await tabTo(page, /^Temporary files/)
  await press('Space')
  await press('F6')
  await tabTo(page, /^Preview cleaning/)
  await press('Enter')
  await expect(page.getByText('Valid until')).toBeVisible()
  await tabTo(page, /^Continue/)
  await press('Enter')
  const ask = page.getByRole('alertdialog')
  await expect(ask.getByRole('heading')).toBeFocused()
  await press('Escape')
  await expect(ask).toBeHidden()
  await expect(page.getByRole('button', { name: 'Continue' }), 'the focus returns to the button').toBeFocused()
  await press('Enter')
  await press('Enter')
  await expect(ask, 'Enter on the question does nothing').toBeVisible()
  await expect(ask.getByRole('button', { name: /^Move to/ })).toBeEnabled()
  for (let n = 0; n < 5; n++) {
    await press('Tab')
    expect(await page.evaluate(() => document.activeElement === document.body || !!document.activeElement?.closest('dialog')), 'the focus stays in the dialog').toBe(true)
  }
  await ask.getByRole('button', { name: /^Move to/ }).focus()
  await press('Enter')
  await expect(title(page)).toContainText(/is in the/)
})

test('a double click does not confirm', async ({ page, computer }) => {
  await scan(page)
  await page.getByRole('button', { name: 'Look: Check first' }).click()
  await page.getByRole('checkbox', { name: /^Temporary files/ }).check()
  await page.getByRole('button', { name: 'Preview cleaning' }).click()
  await page.getByRole('button', { name: 'Continue' }).click()
  await expect(page.getByRole('alertdialog').getByRole('button', { name: /^Move to/ })).toBeDisabled({ timeout: 300 })
  expect((await computer.ask('get_history')).ok).toEqual([])
})

test('a refusing Trash is explained, and the files can be set aside instead', async ({ page, computer }) => {
  await computer.ask('test:trash_refuses', true)
  const clean = async (how?: RegExp) => {
    await scan(page)
    await page.getByRole('button', { name: 'Look: Check first' }).click()
    await page.getByRole('checkbox', { name: /^Temporary files/ }).check()
    await page.getByRole('button', { name: 'Preview cleaning' }).click()
    if (how) await page.getByRole('radio', { name: how }).check()
    await page.getByRole('button', { name: 'Continue' }).click()
    await page.getByRole('alertdialog').getByRole('button', { name: /^Move to|^Set aside/ }).click()
  }
  await clean()
  await expect(title(page)).toHaveText('Nothing was cleaned')
  await expect(page.getByText('PhClean put every file back')).toBeVisible()
  await check(page, 'refused')
  await clean(/^Set aside/)
  await expect(title(page)).toContainText('is set aside')
  await expect(page.getByText('No space is free yet')).toBeVisible()
})

test('problems are explained and nothing hangs', async ({ page, computer }) => {
  await scan(page)
  await page.getByRole('button', { name: 'Look: Check first' }).click()
  await page.getByRole('checkbox', { name: /^Temporary files/ }).check()
  computer.pretend('create_plan', () => ({ err: { code: 'PLAN_EMPTY' } }))
  await page.getByRole('button', { name: 'Preview cleaning' }).click()
  await expect(page.getByText('Nothing left to clean')).toBeVisible()
  await page.getByRole('button', { name: 'Change selection' }).click()
  computer.pretend('create_plan', () => ({ err: { code: 'JOURNAL' } }))
  await page.getByRole('button', { name: 'Preview cleaning' }).click()
  await expect(page.getByRole('alert')).toContainText('The safety record cannot be written')
  await check(page, 'problem')
  computer.pretend('create_plan', (real) => real())
  await page.getByRole('button', { name: 'Try again' }).click()
  await expect(page.getByText('Valid until')).toBeVisible()
  computer.pretend('execute_plan', () => ({ err: { code: 'PLAN_NOT_VALID' } }))
  await page.getByRole('button', { name: 'Continue' }).click()
  await page.getByRole('alertdialog').getByRole('button', { name: /^Move to/ }).click()
  await expect(page.getByText('This preview is too old')).toBeVisible()
})

/** Only the caches that are safe to clean, which are selected already. */
async function preview(page: Page) {
  await scan(page)
  await page.getByRole('button', { name: 'Preview cleaning' }).click()
  await expect(page.getByRole('button', { name: 'Show every file' })).toBeVisible()
}

test('only what is safe to clean can be deleted for good, and only after the system asked', async ({ page, computer }) => {
  await preview(page)
  const forGood = page.getByRole('radio', { name: 'Delete permanently' })
  await expect(forGood, 'deletion is never chosen at first').not.toBeChecked()
  await forGood.check()
  await expect(page.getByText('You cannot undo it. Your system asks you once more.')).toBeVisible()
  await check(page, 'preview-delete')

  computer.pretend('execute_plan', () => ({ err: { code: 'NOT_CONFIRMED' } }))
  await page.getByRole('button', { name: 'Delete permanently' }).click()
  await expect(forGood, 'a no changes nothing').toBeChecked()
  await expect(page.getByRole('alert')).toHaveCount(0)
  expect((await computer.ask('get_history')).ok).toEqual([])

  computer.pretend('execute_plan', (real) => real())
  await page.getByRole('button', { name: 'Delete permanently' }).click()
  await expect(title(page)).toContainText('deleted')
  await expect(page.getByText('These files are gone for good.')).toBeVisible()
  await expect(page.getByRole('button', { name: 'Put everything back' })).toHaveCount(0)
  await check(page, 'result-delete')
  await page.getByRole('link', { name: 'History' }).click()
  await check(page, 'history-delete')

  await scan(page)
  await page.getByRole('button', { name: 'Look: Check first' }).click()
  await page.getByRole('checkbox', { name: /^Temporary files/ }).check()
  await page.getByRole('button', { name: 'Preview cleaning' }).click()
  await expect(forGood, 'files to check first only go to the Trash').toBeDisabled()
})

test('with "Ask me each time", nothing is chosen at first', async ({ page, computer }) => {
  await computer.ask('set_setting', { key: 'first_method', value: 'ask' })
  await preview(page)
  const go = page.getByRole('button', { name: 'Continue' })
  await expect(page.getByRole('radio', { checked: true })).toHaveCount(0)
  await expect(go).toBeDisabled()
  await check(page, 'preview-ask')
  await page.getByRole('radio', { name: /^Move to/ }).check()
  await expect(go).toBeEnabled()
})

test('the version that only looks says so and cannot continue', async ({ page, computer }) => {
  computer.pretend('get_overview', async (real) => {
    const { ok } = await real()
    return { ok: { ...(ok as object), mode: 'look' } }
  })
  await preview(page)
  await expect(page.getByText('This version only looks.', { exact: true })).toBeVisible()
  await expect(page.getByRole('button', { name: 'Continue' })).toBeDisabled()
  await check(page, 'preview-look')
})
