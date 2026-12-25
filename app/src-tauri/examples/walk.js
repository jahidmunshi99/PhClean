// Walks through the main task in the real web view of the system, as a person would: scan, choose, preview, confirm, put back.
// The answers go to the test program through the title of the page, because the page has no other way out.
{
  const say = (text) => { document.title = `walk: ${text}` }
  const rest = (ms) => new Promise((done) => setTimeout(done, ms))
  const until = async (what, test) => {
    for (let n = 0; n < 1200; n++) {
      const found = test()
      if (found) return found
      await rest(50)
    }
    throw new Error(`waited too long for: ${what}. Page: ${document.body.innerText.slice(0, 300)}`)
  }
  const title = (text) => until(`title ${text}`, () => document.querySelector('h1')?.innerText.match(text))
  const named = (role, text) => [...document.querySelectorAll(role)].find((e) => (e.ariaLabel ?? e.innerText).trim().match(text) && !e.disabled)
  const press = async (role, text) => (await until(`${role} ${text}`, () => named(role, text))).click()
  const check = async (page) => {
    const { violations } = await axe.run(document, { runOnly: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'] })
    if (violations.length) throw new Error(`${page}: ${violations.map((v) => `${v.id} ${v.nodes.map((n) => n.target).join(' ')}`).join('; ')}`)
    if (document.documentElement.scrollWidth > innerWidth) throw new Error(`${page} is wider than the window`)
    say(`ok ${page}`)
    await rest(WAIT)
  }
  const blocked = []
  document.addEventListener('securitypolicyviolation', (e) => blocked.push(e.effectiveDirective))

  const walk = async () => {
    await title(/free$/)
    await check('Dashboard')
    await press('button', /^Quick scan/)
    await check('Quick scan')
    await press('button', /^Start quick scan/)
    await title(/can be freed after/)
    await check('Scan results')
    await press('button', /^Look: Check first/)
    await press('input', /^Temporary files/)
    await check('Junk')
    await press('a', /^Caches/)
    await check('Caches')
    await press('button', /^Preview cleaning/)
    await until('the preview', () => document.body.innerText.match(/Valid until/))
    await check('Preview')
    await press('button', /^Continue/)
    await until('the question', () => document.querySelector('dialog[open]'))
    await check('Confirmation')
    await press('button', /^Move to (Trash|Recycle Bin)$/)
    await title(/is in the (Trash|Recycle Bin)/)
    await check('Result')
    await press('button', /^Put everything back/)
    await title(/^History/)
    await press('button', /^Put everything back/)
    await press('button', /^Put back$/)
    await until('the files are back', () => document.body.innerText.match(/files are back in their old folders/))
    await check('History')

    const ask = (name) => __TAURI_INTERNALS__.invoke(name, { args: null }).then(() => 'answered', () => 'refused')
    if ((await ask('delete_everything')) !== 'refused') throw new Error('an unknown command was answered')
    if ((await ask('plugin:window|close')) !== 'refused') throw new Error('a command of the window system was answered')
    await fetch('https://example.com/').then(() => { throw new Error('the page reached the internet') }, () => {})
    if (!blocked.some((d) => d.startsWith('connect-src'))) throw new Error('the content policy did not stop a request')
    say('ok unknown commands and the internet are closed')
    await rest(200)
    say('done')
  }
  addEventListener('error', (e) => say(`failed: ${e.message}`))
  addEventListener('DOMContentLoaded', () => walk().catch((e) => say(`failed: ${e?.message ?? e}`)))
}
