// Tiny WebDriver client for the Tauri window. usage: bun wd.ts <cmd> [args]
import { readFileSync, writeFileSync, existsSync } from 'node:fs'
const SCR = '/tmp/claude-1000/-home-laniina-pherus-pleadli/6d03554a-ba28-4676-b7a6-76cb022695de/scratchpad'
const SIDF = `${SCR}/sid`
const BASE = 'http://127.0.0.1:4444'
const ART = '/home/laniina/pherus/pleadli/docs/dpp/test-artifacts/2026-11-29-completion/screens'
const call = async (method: string, path: string, body?: unknown) => {
  const r = await fetch(BASE + path, { method, headers: { 'content-type': 'application/json' }, body: body === undefined ? undefined : JSON.stringify(body) })
  const j: any = await r.json().catch(() => ({}))
  if (j.value?.error) throw new Error(`${j.value.error}: ${j.value.message?.slice(0, 300)}`)
  return j.value
}
const sid = () => readFileSync(SIDF, 'utf8').trim()
const S = (p: string) => `/session/${sid()}${p}`
const [cmd, ...a] = process.argv.slice(2)
const js = (script: string, args: unknown[] = []) => call('POST', S('/execute/sync'), { script, args })
const find = async (using: string, value: string) => {
  const e = await call('POST', S('/element'), { using, value })
  return Object.values(e)[0] as string
}
const xp = (t: string) => `(//button|//a|//*[@role='tab']|//*[@role='menuitem']|//*[@role='option']|//*[@role='combobox']|//label)[contains(normalize-space(.), ${JSON.stringify(t)})]`
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))
try {
  switch (cmd) {
    case 'new': {
      const v = await call('POST', '/session', { capabilities: { alwaysMatch: { 'tauri:options': { application: '/home/laniina/pherus/pleadli/apps/dpp/src-tauri/target/debug/dpp' } } } })
      writeFileSync(SIDF, v.sessionId)
      console.log('session', v.sessionId)
      break
    }
    case 'end': await call('DELETE', S('')); console.log('ended'); break
    case 'js': console.log(JSON.stringify(await js(a[0]))); break
    case 'url': console.log(await call('GET', S('/url'))); break
    case 'text': console.log(String(await js('return document.body.innerText')).slice(0, Number(a[0] ?? 3000))); break
    case 'click': { const id = await find('css selector', a[0]); await call('POST', S(`/element/${id}/click`), {}); console.log('clicked', a[0]); break }
    case 'clicktext': {
      const els = await call('POST', S('/elements'), { using: 'xpath', value: xp(a[0]) })
      const ids = els.map((e: any) => Object.values(e)[0] as string)
      let done = false
      for (const id of ids) {
        try { await call('POST', S(`/element/${id}/click`), {}); done = true; break } catch { /* hidden or covered: try next */ }
      }
      if (!done) throw new Error('nothing clickable with text ' + a[0])
      console.log('clicked text', a[0])
      break
    }
    case 'type': { const id = await find('css selector', a[0]); await call('POST', S(`/element/${id}/clear`), {}).catch(() => {}); await call('POST', S(`/element/${id}/value`), { text: a[1] }); console.log('typed'); break }
    case 'typeby': { // type into the input that follows a label containing text
      const id = await find('xpath', `//label[contains(normalize-space(.), ${JSON.stringify(a[0])})]//input | //label[contains(normalize-space(.), ${JSON.stringify(a[0])})]//textarea | //*[contains(normalize-space(text()), ${JSON.stringify(a[0])})]/following::input[1]`)
      await call('POST', S(`/element/${id}/clear`), {}).catch(() => {})
      await call('POST', S(`/element/${id}/value`), { text: a[1] })
      console.log('typed in', a[0])
      break
    }
    case 'typeall': { const els = await call('POST', S('/elements'), { using: 'css selector', value: a[0] }); const vals = a[1].split(','); for (let i = 0; i < vals.length; i++) { const id = Object.values(els[i])[0] as string; if (vals[i] !== '-') await call('POST', S('/element/' + id + '/value'), { text: vals[i] }) } console.log('typed all'); break }
    case 'key': { const id = await find('css selector', a[0] ?? 'body'); await call('POST', S(`/element/${id}/value`), { text: a[1] }); break }
    case 'shot': {
      const b64 = await call('GET', S('/screenshot'))
      writeFileSync(`${ART}/${a[0]}.png`, Buffer.from(b64, 'base64'))
      console.log('saved', `${ART}/${a[0]}.png`)
      break
    }
    case 'size': await call('POST', S('/window/rect'), { width: Number(a[0]), height: Number(a[1]) }); console.log('sized'); break
    case 'wait': await sleep(Number(a[0]) * 1000); break
    default: console.log('unknown', cmd)
  }
} catch (e) { console.error('ERR', (e as Error).message); process.exit(1) }
