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
//   <navn>.dra     «x1 y1 x2 y2»: trykk, dra og slipp
//   <navn>.tekst   tekst som skrives der markøren står
//   <navn>.tast    en tast som trykkes der markøren står: Enter, Escape, Tab, piltaster,
//                  Backspace, eller en bokstav, med Control+, Alt+ og Shift+ foran
//   <navn>.fil     «css-velger sti»: velger fila i filfeltet, som et menneske gjør.
//                  Chromium fra snap leser bare under ~/snap/chromium/common/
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
for (const m of ['stopp', 'klar', 'js', 'ut', 'gaa', 'last', 'klikk', 'dra', 'tekst', 'tast', 'fil', 'bilde']) rmSync(merke(m), { force: true })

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
    if (existsSync(merke('dra'))) {
      // «x1 y1 x2 y2»: trykk, dra i små steg, og slipp.
      const [x1, y1, x2, y2] = ta('dra').trim().split(/\s+/).map(Number)
      await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: x1, y: y1 })
      await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: x1, y: y1, button: 'left', clickCount: 1 })
      for (let i = 1; i <= 12; i++) {
        await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: x1 + ((x2 - x1) * i) / 12, y: y1 + ((y2 - y1) * i) / 12, button: 'left', buttons: 1 })
        await sov(25)
      }
      await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: x2, y: y2, button: 'left', clickCount: 1 })
    }
    if (existsSync(merke('tekst'))) await send('Input.insertText', { text: ta('tekst') })
    if (existsSync(merke('fil'))) {
      const linje = ta('fil').trim()
      const skille = linje.lastIndexOf(' ')
      const { result } = await send('DOM.getDocument', { depth: 0 })
      const { result: funnet } = await send('DOM.querySelector', { nodeId: result.root.nodeId, selector: linje.slice(0, skille) })
      await send('DOM.setFileInputFiles', { nodeId: funnet.nodeId, files: [linje.slice(skille + 1)] })
    }
    if (existsSync(merke('tast'))) {
      // «Enter», «Control+z», «Alt+ArrowUp», «Control+Shift+z» …
      const deler = ta('tast').trim().split('+')
      const tast = deler.pop()
      const modifiers = deler.reduce((sum, m) => sum | ({ Alt: 1, Control: 2, Meta: 4, Shift: 8 }[m] ?? 0), 0)
      const KODER = { Enter: 13, Escape: 27, Tab: 9, Backspace: 8, Delete: 46, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Home: 36, End: 35 }
      const bokstav = tast.length === 1
      const kode = bokstav ? tast.toUpperCase().charCodeAt(0) : KODER[tast]
      if (kode) {
        const felles = { key: tast, code: bokstav ? `Key${tast.toUpperCase()}` : tast, windowsVirtualKeyCode: kode, nativeVirtualKeyCode: kode, modifiers }
        const tekst = tast === 'Enter' ? '\r' : bokstav && !(modifiers & 7) ? tast : undefined
        await send('Input.dispatchKeyEvent', { type: tekst ? 'keyDown' : 'rawKeyDown', ...felles, text: tekst })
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
