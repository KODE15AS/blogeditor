// Agentenes verktøy, utført i editoren. Tjeneren legger hvert kall i en
// kø (tjener/src/bro.rs), vinduet henter det her, gjør endringen og
// svarer. Verktøyene er beskrevet for agentene i tjener/src/mcp.rs.
//
// Hver endring er én transaksjon med sitt eget steg i angrehistorikken,
// så brukeren angrer det agenten gjorde med Ctrl+Z, ett kall om gangen.
import type { Editor } from '@tiptap/core'
import { closeHistory } from '@tiptap/pm/history'
import { tilNode } from './adapter'
import { erNoytral, FILTRE, NOYTRAL, regnUt, type Farge } from './bildefilter'
import { fraMedia } from './bilder'
import { blokkFra, erstatt, erstattAlt, finnBlokk, flytt, settAttributter, settInn, settTittel, slett } from './editor'
import { lager } from './lager.svelte'
import { fraMarkdown, tekstTilHtml, tilMarkdown } from './markdown'
import { alle, nyId, type Blokk } from './tre'
import { hentMedia, lastOppBilde, rediger, settAlt, type Bildeendring } from './wp'

type Kall = { id: number; verktoy: string; argumenter: Record<string, unknown> | null }

/** En feil agenten skal lese og kunne rette seg etter. */
class Avvist extends Error {}

const STATUS: Record<string, string> = {
  ny: 'ikke lagret i WordPress ennå',
  draft: 'utkast i WordPress',
  pending: 'venter på godkjenning i WordPress',
  publish: 'publisert',
  future: 'planlagt publisert',
  private: 'privat',
}

function tekst(arg: Record<string, unknown>, felt: string): string | null {
  const v = arg[felt]
  return typeof v === 'string' ? v : null
}

function krev(arg: Record<string, unknown>, felt: string): string {
  const v = tekst(arg, felt)
  if (v === null || v.trim() === '') throw new Avvist(`Mangler «${felt}».`)
  return v
}

/** Skiller det som kommer, fra det brukeren nettopp skrev, i angrehistorikken. */
function nyttSteg(editor: Editor) {
  editor.view.dispatch(closeHistory(editor.state.tr))
}

function blokker(md: string): Blokk[] {
  const b = fraMarkdown(md)
  if (!b.length) throw new Avvist('«innhold» er tomt.')
  return b
}

const fantIkke = (id: string) => new Avvist(`Fant ingen blokk med id «${id}». Les innlegget på nytt: id-ene kan ha endret seg.`)

function les(): string {
  const { tittel, blokker } = lager.innhold()
  const f = lager.felter
  const navn = (id: number) => lager.kategoriliste.find((k) => k.id === id)?.navn ?? `#${id}`
  const uten = alle(blokker).filter((b) => b.name === 'core/image' && !b.attributes.alt).length
  return [
    `Tittel: ${tittel || '(mangler)'}`,
    `Status: ${STATUS[f.status] ?? f.status}${lager.ulagret ? ', med endringer som ikke er lagret' : ''}`,
    `Utdrag: ${f.utdrag || '(mangler)'}`,
    `Kategori: ${f.kategorier.map(navn).join(', ') || '(ingen)'}`,
    `Kategoriene som finnes: ${lager.kategoriliste.map((k) => k.navn).join(', ') || '(ingen)'}`,
    `Fremhevet bilde: ${f.fremhevet ? 'ja' : 'mangler'}`,
    ...(uten ? [`Bilder uten alt-tekst: ${uten}`] : []),
    '',
    blokker.length ? `Innholdet (${blokker.length} blokker):\n\n${tilMarkdown(blokker)}` : 'Innholdet er tomt.',
  ].join('\n')
}

function kategori(navn: string): number {
  const k = lager.kategoriliste.find((x) => x.navn.toLowerCase() === navn.trim().toLowerCase())
  if (!k) throw new Avvist(`Kategorien «${navn}» finnes ikke. Disse finnes: ${lager.kategoriliste.map((x) => x.navn).join(', ') || '(ingen)'}. Brukeren kan lage en ny øverst i innlegget.`)
  return k.id
}

function endreBlokk(editor: Editor, arg: Record<string, unknown>): string {
  const id = krev(arg, 'id')
  const b = finnBlokk(editor, id)
  if (!b) throw fantIkke(id)
  const innhold = tekst(arg, 'innhold')
  if (b.node.type.name === 'bilde') {
    const alt = tekst(arg, 'alt')
    const bildetekst = tekst(arg, 'bildetekst')
    if (alt === null && bildetekst === null) throw new Avvist('Blokken er et bilde. Gi «alt» eller «bildetekst». Selve bildet bytter brukeren.')
    const blokk = blokkFra(b.node)
    if (blokk.name !== 'core/image') throw fantIkke(id)
    if (alt !== null) blokk.attributes.alt = alt.trim()
    if (bildetekst !== null) blokk.attributes.caption = tekstTilHtml(bildetekst.trim())
    editor.view.dispatch(editor.state.tr.replaceWith(b.pos, b.pos + b.node.nodeSize, editor.schema.nodeFromJSON(tilNode(blokk))))
    return 'Bildet er endret.'
  }
  if (b.node.type.name === 'galleri') throw new Avvist('Blokken er et galleri. Endre bildene i det ett for ett, med id-en til hvert bilde.')
  if (innhold === null) throw new Avvist('Gi «innhold» med den nye teksten.')
  if (!b.topp) throw new Avvist('Blokken står inne i et sitat. Endre hele sitatet, med id-en til sitatet.')
  const nye = blokker(innhold)
  // Justeringen brukeren har satt, står når blokken fortsatt er tekst.
  const justering = b.node.attrs.textAlign
  const forste = nye[0]
  if (justering && (forste.name === 'core/paragraph' || forste.name === 'core/heading')) forste.attributes.textAlign = justering
  erstatt(editor, id, nye)
  return nye.length === 1 ? 'Blokken er endret.' : `Blokken er byttet med ${nye.length} blokker. Den første har beholdt id-en.`
}

/** Bildeblokken med id-en, og nummeret i mediebiblioteket. */
function bildeblokk(editor: Editor, id: string) {
  const b = finnBlokk(editor, id)
  if (!b) throw fantIkke(id)
  if (b.node.type.name !== 'bilde') throw new Avvist(`Blokken «${id}» er ikke et bilde. «les_innlegg» viser hvilke blokker som er bilder.`)
  const mediaId = b.node.attrs.mediaId
  if (typeof mediaId !== 'number') throw new Avvist('Bildet er ikke ferdig lastet opp ennå. Prøv igjen om litt.')
  return { node: b.node, mediaId }
}

function base64(blob: Blob): Promise<string> {
  return new Promise((ok, feil) => {
    const r = new FileReader()
    r.onload = () => ok(String(r.result).replace(/^data:[^,]*,/, ''))
    r.onerror = () => feil(r.error)
    r.readAsDataURL(blob)
  })
}

/** Svaret er JSON med bildet i base64. Tjeneren gjør det om til et bilde agenten ser (mcp.rs). */
async function seBilde(editor: Editor, arg: Record<string, unknown>): Promise<string> {
  const id = krev(arg, 'id').trim()
  let mediaId: number
  let alt = ''
  let bildetekst = ''
  if (id === 'fremhevet') {
    const f = lager.felter.fremhevet
    if (!f) throw new Avvist('Innlegget har ikke noe fremhevet bilde.')
    mediaId = f.id
    alt = f.alt
  } else {
    const b = bildeblokk(editor, id)
    mediaId = b.mediaId
    alt = String(b.node.attrs.alt ?? '')
    bildetekst = b.node.textContent
  }
  const [m, svar] = await Promise.all([hentMedia(mediaId), fetch(`/api/wp-bilde/${mediaId}?storrelse=large`)])
  if (!svar.ok) throw new Error((await svar.json().catch(() => null))?.feil ?? `Fikk ikke hentet bildet (status ${svar.status}).`)
  const blob = await svar.blob()
  const storrelse = m.bredde && m.hoyde ? `${m.bredde} × ${m.hoyde} piksler i originalen` : 'størrelsen er ukjent'
  const tekst = `Bildet #${mediaId} (${storrelse}). Alt-tekst: «${alt || '(mangler)'}». Bildetekst: «${bildetekst || '(ingen)'}».`
  return JSON.stringify({ tekst, type: blob.type, data: await base64(blob) })
}

function tall(arg: Record<string, unknown>, felt: string, min: number, maks: number, standard: number): number {
  const v = arg[felt]
  if (v === undefined || v === null) return standard
  if (typeof v !== 'number' || !Number.isFinite(v) || v < min || v > maks) throw new Avvist(`«${felt}» må være et tall fra ${min} til ${maks}.`)
  return v
}

async function redigerBilde(editor: Editor, arg: Record<string, unknown>): Promise<string> {
  const id = krev(arg, 'id')
  const { node, mediaId } = bildeblokk(editor, id)
  const roter = tall(arg, 'roter', 0, 270, 0)
  if (![0, 90, 180, 270].includes(roter)) throw new Avvist('«roter» må være 0, 90, 180 eller 270.')
  let utsnitt: Bildeendring['utsnitt'] = null
  if (arg.utsnitt !== undefined && arg.utsnitt !== null) {
    const u = arg.utsnitt as Record<string, unknown>
    const x = tall(u, 'x', 0, 100, 0)
    const y = tall(u, 'y', 0, 100, 0)
    const bredde = tall(u, 'bredde', 1, 100, 100)
    const hoyde = tall(u, 'hoyde', 1, 100, 100)
    if (x + bredde > 100.5 || y + hoyde > 100.5) throw new Avvist('Utsnittet går utenfor bildet: x + bredde og y + hoyde kan ikke være over 100.')
    if (!(x < 0.5 && y < 0.5 && bredde > 99.5 && hoyde > 99.5)) utsnitt = { x, y, bredde: Math.min(bredde, 100 - x), hoyde: Math.min(hoyde, 100 - y) }
  }
  const filternavn = tekst(arg, 'filter')
  const filter = filternavn === null ? undefined : FILTRE.find((f) => f.navn.toLowerCase() === filternavn.trim().toLowerCase())
  if (filternavn !== null && !filter) throw new Avvist(`Filteret «${filternavn}» finnes ikke. Disse finnes: ${FILTRE.map((f) => f.navn).join(', ')}.`)
  const farge: Farge = {
    lys: tall(arg, 'lys', 50, 150, 100),
    kontrast: tall(arg, 'kontrast', 50, 150, 100),
    metning: tall(arg, 'metning', 0, 200, 100),
    filter: filter?.css ?? NOYTRAL.filter,
  }
  const endring: Bildeendring = { roter: roter as Bildeendring['roter'], vannrett: arg.speilvend === true, loddrett: arg.snu === true, utsnitt }
  if (!endring.roter && !endring.vannrett && !endring.loddrett && !endring.utsnitt && erNoytral(farge)) throw new Avvist('Ingenting å endre. Gi det som skal endres.')
  const alt = String(node.attrs.alt ?? '')
  lager.lasterOpp += 1
  let ny
  try {
    const m = await hentMedia(mediaId)
    ny = erNoytral(farge) ? await rediger(m, endring) : await lastOppBilde(await regnUt(m, endring, farge), true)
    if (alt) await settAlt(ny.id, alt).catch(() => null)
  } finally {
    lager.lasterOpp -= 1
  }
  // Editoren og blokken kan ha endret seg mens bildet ble laget.
  if (lager.editor !== editor || !settAttributter(editor, id, { ...fraMedia(ny), alt, aspectRatio: null, scale: null })) {
    throw new Avvist(`Bildet ble redigert (#${ny.id} i mediebiblioteket), men blokken er borte fra editoren, så det er ikke satt inn.`)
  }
  const storrelse = ny.bredde && ny.hoyde ? ` (${ny.bredde} × ${ny.hoyde} piksler)` : ''
  return `Bildet er redigert. Det nye bildet er #${ny.id}${storrelse}, og originalen #${mediaId} står urørt i mediebiblioteket. Brukeren kan angre. Se på resultatet med «se_bilde».`
}

async function utfor(k: Kall): Promise<string> {
  const editor = lager.editor
  if (!editor || lager.henter) throw new Avvist('Editoren er ikke klar ennå. Prøv igjen om litt.')
  const arg = k.argumenter ?? {}
  if (k.verktoy === 'les_innlegg') return les()
  if (k.verktoy === 'se_bilde') return seBilde(editor, arg)

  nyttSteg(editor)
  try {
    switch (k.verktoy) {
      case 'skriv_innlegg': {
        const nye = blokker(krev(arg, 'innhold'))
        const tittel = tekst(arg, 'tittel')
        const utdrag = tekst(arg, 'utdrag')
        erstattAlt(editor, tittel === null ? null : tittel.trim(), nye)
        if (utdrag !== null) lager.sett({ utdrag: utdrag.trim() })
        return `Innlegget er skrevet: ${nye.length === 1 ? 'én blokk' : `${nye.length} blokker`}. Brukeren ser det i editoren og kan angre.`
      }
      case 'sett_inn': {
        const etter = krev(arg, 'etter')
        const nye = blokker(krev(arg, 'innhold'))
        if (!settInn(editor, etter, nye)) throw fantIkke(etter)
        return `Satt inn ${nye.length === 1 ? 'én blokk' : `${nye.length} blokker`}: ${nye.map((b) => b.id).join(', ')}.`
      }
      case 'endre_blokk':
        return endreBlokk(editor, arg)
      case 'flytt_blokk': {
        const id = krev(arg, 'id')
        const etter = krev(arg, 'etter')
        if (!flytt(editor, id, etter)) throw new Avvist(`Fant ikke blokken «${id}» eller «${etter}» blant blokkene på toppnivå. Les innlegget på nytt.`)
        return 'Blokken er flyttet.'
      }
      case 'slett_blokk': {
        const id = krev(arg, 'id')
        if (!slett(editor, id)) throw fantIkke(id)
        return 'Blokken er slettet. Brukeren kan angre.'
      }
      case 'sett_felter': {
        const tittel = tekst(arg, 'tittel')
        const utdrag = tekst(arg, 'utdrag')
        const kat = tekst(arg, 'kategori')
        if (tittel === null && utdrag === null && kat === null) throw new Avvist('Gi «tittel», «utdrag» eller «kategori».')
        // Kategorien prøves først, så ingenting er endret når den ikke finnes.
        const katId = kat === null ? null : kategori(kat)
        if (tittel !== null) settTittel(editor, tittel.trim())
        if (utdrag !== null) lager.sett({ utdrag: utdrag.trim() })
        if (katId !== null) lager.sett({ kategorier: [katId] })
        return 'Feltene er satt.'
      }
      case 'lagre_utkast': {
        const s = lager.felter.status
        if (s !== 'ny' && s !== 'draft' && s !== 'pending') throw new Avvist(`Innlegget er ${STATUS[s] ?? s}. Da lagrer brukeren selv, med knappen «Oppdater».`)
        await lager.lagre()
        // Et innlegg agenten har ført fram til WordPress, er et forslag
        // skribenten tar stilling til i stripen over innlegget.
        if (s === 'ny' && !lager.felter.forslag) await lager.settForslag({})
        return 'Innlegget er lagret som utkast i WordPress. Det er ikke publisert: det gjør brukeren.'
      }
      case 'rediger_bilde':
        return await redigerBilde(editor, arg)
      case 'ny_versjon': {
        const fra = lager.felter.wpId
        const tittel = lager.innhold().tittel
        await lager.forgren([...lager.felter.kategorier])
        await lager.settForslag({ original: tittel || 'Uten tittel' })
        return `Ny versjon laget og åpnet i editoren. ${fra ? `Originalen (innlegg ${fra} i WordPress) står urørt.` : 'Originalen står urørt i lista.'} Alt du gjør nå, gjelder kopien. Den lagres som utkast først når den lagres. Les innlegget på nytt før du endrer det.`
      }
      default:
        throw new Avvist(`Editoren kjenner ikke verktøyet «${k.verktoy}».`)
    }
  } finally {
    if (lager.editor === editor) nyttSteg(editor)
    lager.agent = Date.now()
  }
}

const sov = (ms: number) => new Promise((r) => setTimeout(r, ms))

/**
 * Henter kallene fra agentene så lenge vinduet er åpent. Svarer med en
 * funksjon som stopper.
 */
export function startVerktoy(): () => void {
  let stoppet = false
  let kontroll = new AbortController()
  // Er editoren åpen i flere vinduer, går kallene til det som sist ble
  // brukt (tjener/src/bro.rs). Vinduet sier hvor lenge det er siden.
  const vindu = nyId()
  let brukt = Date.now()
  let ventet = false
  const bruk = () => {
    const stille = Date.now() - brukt
    brukt = Date.now()
    // Et vindu som har stått stille, melder seg med en gang det tas i bruk.
    if (stille > 5000 && ventet) kontroll.abort()
  }
  const HENDELSER = ['pointerdown', 'keydown', 'focus'] as const
  for (const h of HENDELSER) window.addEventListener(h, bruk, true)

  const kjor = async () => {
    while (!stoppet) {
      try {
        kontroll = new AbortController()
        ventet = true
        const svar = await fetch(`/api/bro/neste?vindu=${vindu}&stille=${Date.now() - brukt}`, { signal: kontroll.signal })
        ventet = false
        if (svar.status === 200) {
          const k = (await svar.json()) as Kall
          let ok = true
          let ut: string
          try {
            ut = await utfor(k)
          } catch (e) {
            ok = false
            ut = e instanceof Avvist ? e.message : `Det gikk ikke: ${(e as Error).message}`
          }
          await fetch('/api/bro/svar', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ id: k.id, ok, tekst: ut }) })
        } else if (svar.status !== 204) await sov(3000)
      } catch (e) {
        // Avbrutt for å melde seg på nytt: spør igjen med en gang.
        if (!stoppet && !(e instanceof DOMException && e.name === 'AbortError')) await sov(3000)
      }
    }
  }
  kjor()
  return () => {
    stoppet = true
    for (const h of HENDELSER) window.removeEventListener(h, bruk, true)
    kontroll.abort()
  }
}
