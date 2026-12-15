// Nettleseren til agentene i Ravnkodr.
//
// Tjeneren starter denne prosessen første gang en agent bruker et
// verktøy fra MCP-tjeneren `ravnkodr-nettleser` (tjener/src/nettleser.rs),
// og stopper den når den har stått ubrukt. Den holder én hodeløs
// Chromium med én side, så en agent kan åpne websiden til Prosjektet,
// klikke og skrive i flere steg, slik et menneske gjør.
//
// Protokollen er én linje JSON inn og én linje JSON ut per kall:
//
//   inn:  { "hva": "aapne", "prosjekt": "…", "rot": "http://127.0.0.1:8501", "bruker": "…", "sti": "/" }
//         { "hva": "klikk", "paa": "Lagre", "rolle": "button", "nr": 1 }
//         { "hva": "skriv", "felt": "Navn", "tekst": "…", "send": true }
//         { "hva": "velg",  "felt": "Rolle", "verdi": "Eier" }
//         { "hva": "se" }
//         { "hva": "bilde", "fil": "/…/bevis.png", "hele": false }
//         { "hva": "lukk" }
//   ut:   { "ok": true, "side": { … } }  eller  { "ok": false, "feil": "…", "side": { … } }
//
// Nettleseren går bare til websiden til Prosjektet (`rot`). En lenke ut
// av den følges ikke.
import { createInterface } from 'node:readline'
import { chromium } from 'playwright-core'

const VINDU = { width: 1280, height: 800 }
const FRIST_MS = 8_000
const MAKS_TEKST = 9_000

let nettleser = null
let kontekst = null
let side = null
// Prosjektet og adressen økten gjelder. Et annet Prosjekt får en ny
// økt, så innloggingen fra det forrige ikke følger med.
let gjelder = { prosjekt: '', rot: '', bruker: '' }
// Det siden har meldt siden forrige svar.
let hendelser = []
let status = null

const noter = (tekst) => {
  if (hendelser.length < 40) hendelser.push(tekst.length > 400 ? tekst.slice(0, 400) + ' …' : tekst)
}

async function lukk() {
  try {
    if (nettleser) await nettleser.close()
  } catch {}
  nettleser = kontekst = side = null
  gjelder = { prosjekt: '', rot: '', bruker: '' }
}

function folg(s) {
  s.on('console', (m) => {
    if (m.type() === 'error') noter(`Feil i konsollen: ${m.text()}`)
  })
  s.on('pageerror', (e) => noter(`Feil i JavaScript: ${e.message}`))
  s.on('requestfailed', (r) => {
    const grunn = r.failure()?.errorText ?? ''
    if (!grunn.includes('ERR_ABORTED')) noter(`Forespørselen feilet (${grunn}): ${r.method()} ${r.url()}`)
  })
  s.on('response', (r) => {
    if (r.request().isNavigationRequest() && r.frame() === s.mainFrame()) status = r.status()
    else if (r.status() >= 400) noter(`Svar ${r.status()}: ${r.request().method()} ${r.url()}`)
  })
  // Et spørsmål fra siden (confirm) ville stoppet alt. Det godtas, og
  // agenten får vite hva det sto.
  s.on('dialog', async (d) => {
    noter(`Siden spurte (${d.type()}): «${d.message()}». Nettleseren svarte OK.`)
    try {
      await d.accept()
    } catch {}
  })
}

async function okt(k) {
  const samme = nettleser && nettleser.isConnected() && gjelder.prosjekt === k.prosjekt && gjelder.rot === k.rot && gjelder.bruker === k.bruker
  if (samme && side && !side.isClosed()) return
  await lukk()
  nettleser = await chromium.launch({ headless: true, args: ['--disable-dev-shm-usage', '--disable-gpu'] })
  kontekst = await nettleser.newContext({
    viewport: VINDU,
    locale: 'nb-NO',
    timezoneId: 'Europe/Oslo',
    // Slik Tailscale Serve fører opp brukeren når Jørn åpner siden.
    extraHTTPHeaders: k.bruker ? { 'Tailscale-User-Login': k.bruker } : {},
  })
  const rot = new URL(k.rot).origin
  // Siden kan hente det den trenger hvor som helst, men selve siden
  // blir stående i Prosjektet.
  await kontekst.route('**/*', (rute) => {
    const f = rute.request()
    let ut = false
    try {
      ut = f.isNavigationRequest() && f.frame().parentFrame() === null && new URL(f.url()).origin !== rot
    } catch {}
    if (ut) {
      noter(`En lenke går ut av websiden til Prosjektet (${f.url()}). Nettleseren følger den ikke.`)
      // Svaret 204 lar siden bli stående der den er.
      return rute.fulfill({ status: 204, body: '' })
    }
    return rute.continue()
  })
  side = await kontekst.newPage()
  folg(side)
  // En lenke som åpner en ny fane, følges ikke: det er bare én side.
  kontekst.on('page', async (ny) => {
    if (ny === side) return
    noter(`Siden åpnet en ny fane (${ny.url() || 'tom'}). Nettleseren følger den ikke. Åpne stien med «aapne» når den hører til Prosjektet.`)
    try {
      await ny.close()
    } catch {}
  })
  gjelder = { prosjekt: k.prosjekt, rot: k.rot, bruker: k.bruker ?? '' }
  hendelser = []
  status = null
}

function maaHaSide() {
  if (!side || side.isClosed()) throw new Error('Ingen side er åpen. Åpne en med «aapne» først.')
}

// Det agenten ser: adressen, tittelen, innholdet slik en skjermleser
// ser det, og det siden har meldt.
async function tilstand() {
  if (!side || side.isClosed()) return null
  try {
    await side.waitForLoadState('load', { timeout: FRIST_MS })
  } catch {}
  try {
    await side.waitForLoadState('networkidle', { timeout: 2_500 })
  } catch {}
  let innhold = ''
  try {
    innhold = await side.locator('body').ariaSnapshot({ timeout: FRIST_MS })
  } catch (e) {
    innhold = `(innholdet lot seg ikke lese: ${e.message.split('\n')[0]})`
  }
  if (innhold.length > MAKS_TEKST) innhold = innhold.slice(0, MAKS_TEKST) + '\n… (resten er kuttet)'
  const u = new URL(side.url())
  const ut = {
    sti: side.url().startsWith(gjelder.rot) ? u.pathname + u.search + u.hash : side.url(),
    tittel: await side.title().catch(() => ''),
    status,
    innhold,
    hendelser,
  }
  hendelser = []
  return ut
}

// Finner det som skal klikkes: først det som heter nøyaktig det
// agenten skrev, så det som inneholder det.
const ROLLER = ['button', 'link', 'tab', 'menuitem', 'checkbox', 'radio', 'switch', 'option']

async function finn(kandidater, hva, nr) {
  for (const k of kandidater) {
    const synlige = k.filter({ visible: true })
    const antall = await synlige.count()
    if (antall === 0) continue
    if (nr) {
      if (nr > antall) throw new Error(`Det er bare ${antall} som passer «${hva}», ikke ${nr}.`)
      return synlige.nth(nr - 1)
    }
    if (antall === 1) return synlige.first()
    const liste = []
    for (let i = 0; i < Math.min(antall, 8); i++) {
      const e = synlige.nth(i)
      const tekst = (await e.evaluate((el) => `<${el.tagName.toLowerCase()}> ${(el.innerText || el.getAttribute('aria-label') || el.getAttribute('value') || '').trim().slice(0, 80)}`)).replace(/\s+/g, ' ')
      liste.push(`${i + 1}: ${tekst}`)
    }
    throw new Error(`${antall} elementer passer «${hva}». Velg ett med «nr»:\n${liste.join('\n')}`)
  }
  throw new Error(`Fant ikke «${hva}» på siden. Se innholdet under, og bruk navnet slik det står der.`)
}

function klikkbare(hva, rolle) {
  if (hva.startsWith('css=')) return [side.locator(hva.slice(4))]
  if (rolle) return [side.getByRole(rolle, { name: hva, exact: true }), side.getByRole(rolle, { name: hva })]
  return [
    ...ROLLER.map((r) => side.getByRole(r, { name: hva, exact: true })),
    side.getByLabel(hva, { exact: true }),
    side.getByText(hva, { exact: true }),
    ...ROLLER.map((r) => side.getByRole(r, { name: hva })),
    side.getByText(hva),
  ]
}

function felter(felt) {
  if (felt.startsWith('css=')) return [side.locator(felt.slice(4))]
  return [
    side.getByLabel(felt, { exact: true }),
    side.getByPlaceholder(felt, { exact: true }),
    side.getByRole('textbox', { name: felt, exact: true }),
    side.getByRole('combobox', { name: felt, exact: true }),
    side.getByLabel(felt),
    side.getByPlaceholder(felt),
    side.getByRole('textbox', { name: felt }),
    side.getByRole('combobox', { name: felt }),
  ]
}

async function utfor(k) {
  switch (k.hva) {
    case 'aapne': {
      await okt(k)
      const sti = String(k.sti || '/')
      if (!sti.startsWith('/') || sti.startsWith('//')) throw new Error('Stien må begynne med én skråstrek, for eksempel «/» eller «/kontakter».')
      status = null
      await side.goto(gjelder.rot + sti, { waitUntil: 'load', timeout: 30_000 })
      return
    }
    case 'klikk': {
      maaHaSide()
      const e = await finn(klikkbare(String(k.paa ?? ''), k.rolle), k.paa, k.nr)
      // Uten dette venter klikket til fristen går ut.
      if (!(await e.isEnabled())) throw new Error(`«${k.paa}» er slått av (disabled) og kan ikke klikkes nå.`)
      await e.click({ timeout: FRIST_MS })
      return
    }
    case 'skriv': {
      maaHaSide()
      const e = await finn(felter(String(k.felt ?? '')), k.felt, k.nr)
      if (!(await e.isEditable().catch(() => true))) throw new Error(`Feltet «${k.felt}» er slått av eller kan ikke skrives i nå.`)
      await e.fill(String(k.tekst ?? ''), { timeout: FRIST_MS })
      if (k.send) await e.press('Enter', { timeout: FRIST_MS })
      return
    }
    case 'velg': {
      maaHaSide()
      const e = await finn(felter(String(k.felt ?? '')), k.felt, k.nr)
      const verdi = String(k.verdi ?? '')
      try {
        await e.selectOption({ label: verdi }, { timeout: FRIST_MS })
      } catch {
        await e.selectOption(verdi, { timeout: FRIST_MS })
      }
      return
    }
    case 'se':
      maaHaSide()
      return
    case 'bilde':
      maaHaSide()
      await side.screenshot({ path: k.fil, fullPage: !!k.hele, type: 'png', timeout: 20_000 })
      return
    default:
      throw new Error(`Ukjent kall: ${k.hva}`)
  }
}

const svar = (o) => process.stdout.write(JSON.stringify(o) + '\n')

// Ett kall om gangen, i den rekkefølgen de kommer.
let ko = Promise.resolve()
createInterface({ input: process.stdin }).on('line', (linje) => {
  ko = ko.then(async () => {
    let k
    try {
      k = JSON.parse(linje)
    } catch {
      return svar({ ok: false, feil: 'Kallet er ikke JSON.' })
    }
    if (k.hva === 'lukk') {
      await lukk()
      return svar({ ok: true })
    }
    try {
      await utfor(k)
      svar({ ok: true, side: await tilstand() })
    } catch (e) {
      // Første linje er det som gikk galt. Resten er loggen til Playwright.
      const feil = String(e?.message ?? e).split('\nCall log:')[0].trim()
      svar({ ok: false, feil, side: await tilstand().catch(() => null) })
    }
  })
})
process.stdin.on('end', async () => {
  await lukk()
  process.exit(0)
})
