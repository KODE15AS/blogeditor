// Agentenes verktøy, utført i editoren. Tjeneren legger hvert kall i en
// kø (tjener/src/bro.rs), vinduet henter det her, gjør endringen og
// svarer. Verktøyene er beskrevet for agentene i tjener/src/mcp.rs.
//
// Hver endring er én transaksjon med sitt eget steg i angrehistorikken,
// så brukeren angrer det agenten gjorde med Ctrl+Z, ett kall om gangen.
import type { Editor } from '@tiptap/core'
import { closeHistory } from '@tiptap/pm/history'
import { tilNode } from './adapter'
import { blokkFra, erstatt, erstattAlt, finnBlokk, flytt, settInn, settTittel, slett } from './editor'
import { lager } from './lager.svelte'
import { fraMarkdown, tekstTilHtml, tilMarkdown } from './markdown'
import { alle, nyId, type Blokk } from './tre'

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

async function utfor(k: Kall): Promise<string> {
  const editor = lager.editor
  if (!editor || lager.henter) throw new Avvist('Editoren er ikke klar ennå. Prøv igjen om litt.')
  const arg = k.argumenter ?? {}
  if (k.verktoy === 'les_innlegg') return les()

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
        return 'Innlegget er lagret som utkast i WordPress. Det er ikke publisert: det gjør brukeren.'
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
