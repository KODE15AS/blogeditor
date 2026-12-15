// Bilder inn i innlegget. Bildet står i innlegget med en gang, fra fila
// i nettleseren, mens det lastes opp til WordPress. Når WordPress har
// det, byttes adressen. Byttet er ikke et steg i angrehistorikken:
// «Angre» fjerner bildet, ikke opplastingen.
import type { Editor } from '@tiptap/core'
import type { Node } from './adapter'
import { settAttributter, settInnHer, slett } from './editor'
import { lager } from './lager.svelte'
import { nyId } from './tre'
import { lastOppBilde, standardstorrelse, type Media } from './wp'

function bildenode(id: string, url: string): Node {
  return { type: 'bilde', attrs: { blokkId: id, url, alt: '', mediaId: null } }
}

/** Attributtene et bilde fra mediebiblioteket settes inn med. */
export function fraMedia(m: Media): Record<string, unknown> {
  return { mediaId: m.id, alt: m.alt, linkDestination: 'none', ...standardstorrelse(m) }
}

/** Bildene som er lastet opp i denne økten: den midlertidige adressen, og det WordPress ga. */
const ferdige = new Map<string, Record<string, unknown>>()

/**
 * «Gjør om» etter «Angre» setter bildet inn igjen med den midlertidige
 * adressen. Er bildet lastet opp i mellomtiden, får det adressen fra
 * WordPress her. Kalles ved hver endring i dokumentet.
 */
export function rettMidlertidige(editor: Editor) {
  if (!ferdige.size) return
  const rettes: { id: string; attributter: Record<string, unknown> }[] = []
  editor.state.doc.descendants((node) => {
    const a = node.type.name === 'bilde' ? ferdige.get(String(node.attrs.url)) : undefined
    if (a) rettes.push({ id: String(node.attrs.blokkId), attributter: a })
    return node.type.name === 'galleri' || node.type.name === 'doc'
  })
  for (const r of rettes) settAttributter(editor, r.id, r.attributter, false)
}

async function lastOpp(editor: Editor, id: string, fil: File, midlertidig: string): Promise<string> {
  lager.lasterOpp += 1
  try {
    const m = await lastOppBilde(fil)
    // Bildet hentes før adressen byttes, så det ikke blinker.
    await new Promise<void>((ferdig) => {
      const img = new Image()
      img.onload = img.onerror = () => ferdig()
      img.src = standardstorrelse(m).url
    })
    ferdige.set(midlertidig, fraMedia(m))
    settAttributter(editor, id, fraMedia(m), false)
    lager.merk()
    return ''
  } catch (e) {
    slett(editor, id, false)
    return (e as Error).message
  } finally {
    lager.lasterOpp -= 1
    URL.revokeObjectURL(midlertidig)
  }
}

/**
 * Setter bildene inn der brukeren står (eller ved `pos`), ett for ett,
 * eller som ett galleri. Svarer med feilene, én per bilde som ikke gikk.
 */
export async function settInnBilder(editor: Editor, filer: File[], pos: number | null, somGalleri: boolean): Promise<string[]> {
  if (!filer.length) return []
  const bilder = filer.map((fil) => ({ fil, id: nyId(), url: URL.createObjectURL(fil) }))
  if (somGalleri) {
    settInnHer(editor, { type: 'galleri', attrs: { blokkId: nyId(), linkTo: 'none' }, content: bilder.map((b) => bildenode(b.id, b.url)) }, pos)
  } else {
    // Hvert bilde settes inn etter det forrige, som nå er valgt.
    bilder.forEach((b, i) => settInnHer(editor, bildenode(b.id, b.url), i === 0 ? pos : null))
  }
  const feil = await Promise.all(bilder.map((b) => lastOpp(editor, b.id, b.fil, b.url)))
  return feil.filter(Boolean)
}

/** Bytter bildet i en blokk med en ny fil. */
export async function byttBilde(editor: Editor, id: string, fil: File): Promise<string> {
  lager.lasterOpp += 1
  try {
    const m = await lastOppBilde(fil)
    // Utsnittet og bredden gjaldt det gamle bildet.
    settAttributter(editor, id, { ...fraMedia(m), width: null, height: null, aspectRatio: null, scale: null })
    return ''
  } catch (e) {
    return (e as Error).message
  } finally {
    lager.lasterOpp -= 1
  }
}

/** Legger bilder til i et galleri. */
export async function leggTilIGalleri(editor: Editor, galleriId: string, filer: File[]): Promise<string[]> {
  const bilder = filer.map((fil) => ({ fil, id: nyId(), url: URL.createObjectURL(fil) }))
  let funnet = false
  editor.state.doc.descendants((node, pos) => {
    if (funnet || node.attrs.blokkId !== galleriId) return !funnet
    funnet = true
    const noder = bilder.map((b) => editor.schema.nodeFromJSON(bildenode(b.id, b.url)))
    editor.view.dispatch(editor.state.tr.insert(pos + node.nodeSize - 1, noder))
    return false
  })
  if (!funnet) return ['Fant ikke galleriet.']
  const feil = await Promise.all(bilder.map((b) => lastOpp(editor, b.id, b.fil, b.url)))
  return feil.filter(Boolean)
}
