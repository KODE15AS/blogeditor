// Holder et nettleservindu åpent mot Blogeditor fra raven, for prøvene.
//
//   node test/vindu.mjs <navn> <adresse> [minutter]
//
// Zoo Code arbeider bare mens et vindu har editoren åpen og synlig.
// Dette vinduet er en hodeløs Chromium som er synlig hele tiden. Samme
// grep som skript/hugr-vindu.mjs i Cadifai.
//
// Vinduet styres med filer i /tmp/blogeditor-vindu/:
//   <navn>.bilde   skjermbilde til <navn>.png
//   <navn>.js      JavaScript som kjøres i siden, svaret i <navn>.ut
//   <navn>.gaa     adresse vinduet skal gå til
//   <navn>.last    last siden på nytt
//   <navn>.klikk   «x y»: et museklikk der
//   <navn>.tekst   tekst som skrives der markøren står
//   <navn>.tast    en tast som trykkes der markøren står: Enter, Escape eller Tab
//   <navn>.stopp   lukk vinduet
// Forespørsler som feiler, og svar fra 500 og opp, skrives i <navn>.nett.
// <navn>.klar finnes mens vinduet er oppe.
//
// BLOGEDITOR_VINDU=420,900 gir et smalt vindu, som på mobil.
//
// Med BLOGEDITOR_BRUKER satt sender vinduet Tailscale-User-Login med den
// brukeren, slik Tailscale Serve gjør. Uten den slipper ikke tjeneren
// vinduet inn.
import { spawn } from 'node:child_process'
import { appendFileSync, existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs'

const [navn, adresse, min] = process.argv.slice(2)
const minutter = Number(min ?? 60)
if (!navn || !/^[a-z0-9-]{1,30}$/.test(navn) || !adresse || !(minutter > 0)) {
  console.error('Bruk: node test/vindu.mjs <navn> <adresse> [minutter]')
  process.exit(2)
}

const MAPPE = '/tmp/blogeditor-vindu'
mkdirSync(MAPPE, { recursive: true })
const merke = (hva) => `${MAPPE}/${navn}.${hva}`
for (const m of ['stopp', 'klar', 'js', 'ut', 'gaa', 'last', 'klikk', 'tekst', 'tast', 'bilde']) rmSync(merke(m), { force: true })

const port = 9400 + Math.floor(Math.random() * 400)
// «bredde,høyde». Et smalt vindu prøver flaten slik den er på mobil.
const storrelse = /^\d{3,4},\d{3,4}$/.test(process.env.BLOGEDITOR_VINDU ?? '') ? process.env.BLOGEDITOR_VINDU : '1500,950'
// Chromium fra snap får bare skrive under ~/snap.
const profil = `${process.env.HOME}/snap/chromium/common/blogeditor-vindu-${navn}`
rmSync(profil, { recursive: true, force: true })
const chrome = spawn(
  '/snap/bin/chromium',
  ['--headless=new', '--no-sandbox', '--disable-gpu', `--remote-debugging-port=${port}`, `--window-size=${storrelse}`, `--user-data-dir=${profil}`, 'about:blank'],
  { stdio: 'ignore' }
)
const sov = (ms) => new Promise((r) => setTimeout(r, ms))
const naa = () => new Date().toISOString().slice(11, 19) + 'Z'
const ta = (hva) => {
  const innhold = readFileSync(merke(hva), 'utf8')
  rmSync(merke(hva), { force: true })
  return innhold
}

let kode = 0
try {
  let maal
  for (let i = 0; i < 80 && !maal; i++) {
    await sov(250)
    try {
      maal = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === 'page')
    } catch {}
  }
  if (!maal) throw new Error('Chromium svarte ikke')
  const ws = new WebSocket(maal.webSocketDebuggerUrl)
  await new Promise((r, f) => {
    ws.onopen = r
    ws.onerror = () => f(new Error('fikk ikke kontakt med Chromium'))
  })
  let id = 0
  const venter = new Map()
  const adresser = new Map()
  ws.onmessage = (e) => {
    const m = JSON.parse(e.data)
    if (m.method === 'Network.requestWillBeSent') adresser.set(m.params.requestId, m.params.request.url)
    if (m.method === 'Network.loadingFailed') {
      appendFileSync(merke('nett'), `${naa()} FEILET ${m.params.errorText}${m.params.canceled ? ' (avbrutt)' : ''} ${adresser.get(m.params.requestId) ?? '?'}\n`)
    }
    if (m.method === 'Network.responseReceived' && m.params.response.status >= 500) {
      appendFileSync(merke('nett'), `${naa()} ${m.params.response.status} ${m.params.response.url}\n`)
    }
    if (m.id && venter.has(m.id)) {
      venter.get(m.id)(m)
      venter.delete(m.id)
    }
  }
  const send = (method, params = {}) =>
    new Promise((r) => {
      venter.set(++id, r)
      ws.send(JSON.stringify({ id, method, params }))
    })
  await send('Page.enable')
  await send('Runtime.enable')
  // Editoren regner vinduet som i bruk bare når det har fokus.
  await send('Emulation.setFocusEmulationEnabled', { enabled: true })
  await send('Network.enable')
  if (process.env.BLOGEDITOR_BRUKER) {
    await send('Network.setExtraHTTPHeaders', { headers: { 'Tailscale-User-Login': process.env.BLOGEDITOR_BRUKER } })
  }
  await send('Page.navigate', { url: adresse })
  writeFileSync(merke('klar'), naa() + '\n')
  console.log(naa(), 'vinduet er oppe:', adresse)

  const slutt = Date.now() + minutter * 60_000
  while (Date.now() < slutt && !existsSync(merke('stopp'))) {
    await sov(200)
    if (existsSync(merke('gaa'))) await send('Page.navigate', { url: ta('gaa').trim() })
    if (existsSync(merke('last'))) {
      rmSync(merke('last'), { force: true })
      await send('Page.reload')
    }
    if (existsSync(merke('klikk'))) {
      const [x, y] = ta('klikk').trim().split(/\s+/).map(Number)
      for (const type of ['mousePressed', 'mouseReleased']) {
        await send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 })
      }
    }
    if (existsSync(merke('tekst'))) await send('Input.insertText', { text: ta('tekst') })
    if (existsSync(merke('tast'))) {
      const tast = ta('tast').trim()
      const kode = { Enter: 13, Escape: 27, Tab: 9 }[tast]
      if (kode) {
        const felles = { key: tast, code: tast, windowsVirtualKeyCode: kode, nativeVirtualKeyCode: kode }
        await send('Input.dispatchKeyEvent', { type: 'keyDown', ...felles, text: tast === 'Enter' ? '\r' : undefined })
        await send('Input.dispatchKeyEvent', { type: 'keyUp', ...felles })
      }
    }
    if (existsSync(merke('js'))) {
      const svar = await send('Runtime.evaluate', { expression: ta('js'), returnByValue: true, awaitPromise: true })
      const ut = svar.result?.exceptionDetails
        ? { feil: svar.result.exceptionDetails.exception?.description ?? svar.result.exceptionDetails.text }
        : { verdi: svar.result?.result?.value }
      // Skrives ferdig før den får navnet sitt, så den aldri leses halv.
      writeFileSync(merke('ut.tmp'), JSON.stringify(ut))
      renameSync(merke('ut.tmp'), merke('ut'))
    }
    if (existsSync(merke('bilde'))) {
      rmSync(merke('bilde'), { force: true })
      const b = await send('Page.captureScreenshot', { format: 'png' })
      if (b.result?.data) {
        writeFileSync(merke('png.tmp'), Buffer.from(b.result.data, 'base64'))
        renameSync(merke('png.tmp'), merke('png'))
      }
    }
  }
  console.log(naa(), existsSync(merke('stopp')) ? 'stoppet' : `tiden er ute (${minutter} min)`)
} catch (e) {
  console.error(naa(), 'FEIL:', e.message)
  kode = 1
} finally {
  chrome.kill()
  await sov(300)
  rmSync(profil, { recursive: true, force: true })
  rmSync(merke('klar'), { force: true })
  rmSync(merke('stopp'), { force: true })
}
process.exit(kode)
