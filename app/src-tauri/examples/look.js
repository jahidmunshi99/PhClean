// Uses the version that looks at real files: a deep scan of the whole drive, while a clock watches how long the page is
// ever busy. The numbers are the targets NFR-03: an answer within 100 ms during a scan, the end within a second.
{
  const say = (text) => { document.title = `walk: ${text}` }
  const rest = (ms) => new Promise((done) => setTimeout(done, ms))
  const until = async (what, test, seconds = 60) => {
    for (const end = performance.now() + seconds * 1000; performance.now() < end; await rest(10)) {
      const found = test()
      if (found) return found
    }
    throw new Error(`waited too long for: ${what}. Page: ${document.body.innerText.slice(0, 300)}`)
  }
  const named = (role, text) => [...document.querySelectorAll(role)].find((e) => (e.ariaLabel ?? e.labels?.[0]?.innerText ?? e.innerText).trim().match(text) && !e.disabled)
  const press = async (role, text) => (await until(`${role} ${text}`, () => named(role, text))).click()
  const title = (text, seconds) => until(`title ${text}`, () => document.querySelector('h1')?.innerText.match(text), seconds)
  const ask = (name) => __TAURI_INTERNALS__.invoke(name, { args: null })
  const done = async (text) => { say(`ok ${text}`); await rest(100) }

  const watch = () => {
    const gaps = [], answers = []
    let on = true, last = performance.now()
    const frame = (now) => {
      gaps.push(performance.now() - last)
      last = performance.now()
      if (on) requestAnimationFrame(frame)
    }
    requestAnimationFrame(frame)
    const asking = (async () => {
      while (on) {
        const start = performance.now()
        await ask('get_job')
        answers.push(performance.now() - start)
        await rest(50)
      }
    })()
    return async () => {
      on = false
      await asking
      const of = (all, share) => Math.round([...all].sort((a, b) => a - b)[Math.floor((all.length - 1) * share)])
      return { frames: gaps.length, usual: of(gaps, 0.5), slow: of(gaps, 0.99), longest: of(gaps, 1), answer: of(answers, 0.99), slowest: of(answers, 1) }
    }
  }
  const text = (w) => `${w.frames} frames, usually ${w.usual} ms apart, 99 of 100 within ${w.slow} ms, longest ${w.longest} ms. Answers of the engine: 99 of 100 within ${w.answer} ms, slowest ${w.slowest} ms`
  const wrong = []

  const look = async () => {
    await title(/^See what fills your disk/)
    await press('button', /^Set up PhClean/)
    await press('button', /^Skip setup/)
    await title(/free$/)
    const { mode } = await ask('get_overview')
    if (mode !== 'look') throw new Error(`this is the version ${mode}`)

    const scan = async (copies) => {
      await press('a', /^Dashboard/)
      await press('button', /^Deep scan/)
      const drives = await until('the drives', () => { const all = [...document.querySelectorAll('input[id^=place-]')]; return all.length > 1 && all })
      // The drive with the home folder. Some computers have a small second one.
      const [home, ...places] = await ask('get_places')
      const own = places.filter((p) => home.path.startsWith(p.path)).sort((a, b) => b.path.length - a.path.length)[0]
      for (const box of drives) if (box.checked !== (box.id === `place-${own.id}`)) box.click()
      if (copies) await press('input', /^Duplicates/)
      await rest(100)
      await press('button', /^Start deep scan/)
      await until('the scan', () => named('button', /^Stop scan/))
    }
    await scan(false)
    let stop = watch()
    const start = performance.now()
    // At a limit, the scan is stopped. The numbers count, not the end.
    const end = await until('the end of the scan', () => (document.querySelector('.hb') ? 'complete' : performance.now() - start > LIMIT * 1000 && 'stopped'), LIMIT + 60)
    const job = await ask('get_job')
    let seen = await stop()
    const speed = `${job.files} files and ${job.folders} folders in ${Math.round((performance.now() - start) / 1000)} s, ${end}`
    await done(`scan of the whole drive: ${speed}. ${text(seen)}`)
    if (seen.slow > 100 || seen.answer > 100) wrong.push('the page was too slow during the scan')

    if (end === 'complete') {
      stop = watch()
      for (const [link, sign] of [[/^Map/, '.map button'], [/^Large files/, '.line.at, .empty, table'], [/^Storage/, '.hb']]) {
        await press('a', link)
        await until(`${link}`, () => document.querySelector(sign))
        await rest(300)
      }
      seen = await stop()
      await done(`pages with all files: ${text(seen)}`)
      if (seen.longest > 1000) wrong.push('a page with all files was too slow')
      // The search for copies reads whole files. That is the hardest moment to stop.
      await scan(true)
    }
    await rest(2500)
    // The whole drive can have ended at the very last moment.
    if (!named('button', /^Stop scan/)) await scan(true)
    const stopping = performance.now()
    await press('button', /^Stop scan/)
    let engine = 0
    while (!engine && performance.now() - stopping < 20000) {
      if ((await ask('get_job')).state === 'stopped') engine = Math.round(performance.now() - stopping)
      else await rest(5)
    }
    await until('the scan to stop', () => !named('button', /^Stop scan/) && document.querySelector('h1')?.innerText.match(/free$/))
    const took = Math.round(performance.now() - stopping)
    await done(`a scan stopped after ${engine} ms, and the first page was back after ${took} ms`)
    if (!engine || engine > 1000) wrong.push('stopping took too long')
    if (wrong.length) throw new Error(wrong.join(', '))
    say('done')
  }
  addEventListener('error', (e) => say(`failed: ${e.message}`))
  addEventListener('DOMContentLoaded', () => look().catch((e) => say(`failed: ${e?.message ?? e}`)))
}
