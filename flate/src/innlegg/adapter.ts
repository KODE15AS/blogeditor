// Adapteren mellom blokktreet og dokumentet i editoren (ProseMirror, i
// JSON). Den er tapsfri for de fem blokkene og for fet, kursiv og lenker:
// tre → dokument → tre gir det samme treet.
//
// Dokumentet er `tittel` og så blokkene. Tittelen er første node, så den
// deler angrehistorikk og tastatur med resten.
import { UkjentTekst, fraHtml, tilHtml, type Innhold } from './rik'
import type { Avsnitt, Bilde, Blokk, Galleri, Overskrift, Sitat } from './tre'

export type Node = { type: string; attrs?: Record<string, unknown>; content?: Node[]; text?: string; marks?: { type: string; attrs?: Record<string, unknown> }[] }
export type Dokument = { type: 'doc'; content: Node[] }

/**
 * Stilen på tittelen. Den er ikke en blokk i WordPress, så den lagres på
 * innlegget (`blogeditor_tittel_*`), og broen legger den på tittelen på
 * nettsiden. Det som ikke er satt, følger temaet.
 */
export type Tittelstil = { justering?: 'center' | 'right'; storrelse?: number }

function innhold(html: string): { content?: Node[] } {
  const i = fraHtml(html) as Node[]
  return i.length ? { content: i } : {}
}

function avsnitt(b: Avsnitt): Node {
  return { type: 'paragraph', attrs: { blokkId: b.id, textAlign: b.attributes.textAlign ?? null }, ...innhold(b.attributes.content) }
}

function bilde(b: Bilde): Node {
  const a = b.attributes
  return {
    type: 'bilde',
    attrs: {
      blokkId: b.id,
      mediaId: a.id ?? null,
      url: a.url,
      alt: a.alt,
      align: a.align ?? null,
      sizeSlug: a.sizeSlug ?? null,
      width: a.width ?? null,
      height: a.height ?? null,
      aspectRatio: a.aspectRatio ?? null,
      scale: a.scale ?? null,
      linkDestination: a.linkDestination ?? null,
    },
    ...innhold(a.caption),
  }
}

/** Noden i editoren for en blokk. */
export function tilNode(b: Blokk): Node {
  switch (b.name) {
    case 'core/paragraph':
      return avsnitt(b)
    case 'core/heading':
      return { type: 'heading', attrs: { blokkId: b.id, level: b.attributes.level, textAlign: b.attributes.textAlign ?? null }, ...innhold(b.attributes.content) }
    case 'core/image':
      return bilde(b)
    case 'core/gallery':
      return {
        type: 'galleri',
        attrs: {
          blokkId: b.id,
          columns: b.attributes.columns ?? null,
          caption: b.attributes.caption,
          imageCrop: b.attributes.imageCrop ?? null,
          linkTo: b.attributes.linkTo ?? null,
          align: b.attributes.align ?? null,
        },
        content: b.innerBlocks.map(bilde),
      }
    case 'core/quote':
      return { type: 'blockquote', attrs: { blokkId: b.id, citation: b.attributes.citation }, content: b.innerBlocks.map(avsnitt) }
  }
}

/** Dokumentet for et innlegg. Uten blokker får det ett tomt avsnitt. */
export function tilDokument(tittel: string, blokker: Blokk[], stil: Tittelstil = {}): Dokument {
  return {
    type: 'doc',
    content: [
      { type: 'tittel', attrs: { justering: stil.justering ?? null, storrelse: stil.storrelse ?? null }, ...(tittel ? { content: [{ type: 'text', text: tittel }] } : {}) },
      ...(blokker.length ? blokker.map(tilNode) : [{ type: 'paragraph' }]),
    ],
  }
}

/** Bare attributtene som er satt, i en fast rekkefølge. */
function satt<T extends Record<string, unknown>>(a: Record<string, unknown>): T {
  return Object.fromEntries(Object.entries(a).filter(([, v]) => v !== null && v !== undefined)) as T
}

function id(n: Node): string {
  return String(n.attrs?.blokkId ?? '')
}

function fraAvsnitt(n: Node): Avsnitt {
  return { id: id(n), name: 'core/paragraph', attributes: satt({ content: tilHtml(n.content as Innhold[]), textAlign: n.attrs?.textAlign }) }
}

function fraBilde(n: Node): Bilde {
  const a = n.attrs ?? {}
  return {
    id: id(n),
    name: 'core/image',
    attributes: satt({
      id: a.mediaId,
      url: a.url ?? '',
      alt: a.alt ?? '',
      caption: tilHtml(n.content as Innhold[]),
      align: a.align,
      sizeSlug: a.sizeSlug,
      width: a.width,
      height: a.height,
      aspectRatio: a.aspectRatio,
      scale: a.scale,
      linkDestination: a.linkDestination,
    }),
  }
}

/** Blokken for en node i editoren. */
export function fraNode(n: Node): Blokk {
  const a = n.attrs ?? {}
  switch (n.type) {
    case 'paragraph':
      return fraAvsnitt(n)
    case 'heading':
      return { id: id(n), name: 'core/heading', attributes: satt({ content: tilHtml(n.content as Innhold[]), level: a.level ?? 2, textAlign: a.textAlign }) } as Overskrift
    case 'bilde':
      return fraBilde(n)
    case 'galleri':
      return {
        id: id(n),
        name: 'core/gallery',
        attributes: satt({ columns: a.columns, caption: a.caption ?? '', imageCrop: a.imageCrop, linkTo: a.linkTo, align: a.align }),
        innerBlocks: (n.content ?? []).map(fraBilde),
      } as Galleri
    case 'blockquote':
      return { id: id(n), name: 'core/quote', attributes: { citation: String(a.citation ?? '') }, innerBlocks: (n.content ?? []).map(fraAvsnitt) } as Sitat
    default:
      throw new Error(`Dokumentet har noden «${n.type}», som ikke er en blokk`)
  }
}

function renTekst(n: Node): string {
  return (n.content ?? []).map((b) => (b.type === 'text' ? (b.text ?? '') : ' ')).join('')
}

/** Tittelen, stilen på den og blokkene i dokumentet. */
export function fraDokument(dok: Dokument): { tittel: string; tittelstil: Tittelstil; blokker: Blokk[] } {
  const [forste, ...resten] = dok.content
  const harTittel = forste?.type === 'tittel'
  return {
    tittel: harTittel ? renTekst(forste).trim() : '',
    tittelstil: harTittel ? satt<Tittelstil>({ justering: forste.attrs?.justering, storrelse: forste.attrs?.storrelse }) : {},
    blokker: (harTittel ? resten : dok.content).map(fraNode),
  }
}

/**
 * Det samme treet uten de tomme avsnittene sist. Editoren holder alltid
 * et tomt avsnitt nederst å skrive i, og det skal ikke lagres.
 */
export function utenTommeSist(blokker: Blokk[]): Blokk[] {
  const ut = [...blokker]
  while (ut.length) {
    const siste = ut[ut.length - 1]
    if (siste.name !== 'core/paragraph' || siste.attributes.content !== '') break
    ut.pop()
  }
  return ut
}

/** Det i teksten som editoren ikke kan vise. Tom liste: alt kan redigeres. */
export function ukjentTekst(blokker: Blokk[]): string[] {
  const ut: string[] = []
  const prov = (html: string) => {
    try {
      fraHtml(html)
    } catch (e) {
      if (!(e instanceof UkjentTekst)) throw e
      if (!ut.includes(e.message)) ut.push(e.message)
    }
  }
  const gaa = (b: Blokk) => {
    if (b.name === 'core/paragraph' || b.name === 'core/heading') prov(b.attributes.content)
    else if (b.name === 'core/image') prov(b.attributes.caption)
    else if (b.name === 'core/gallery') b.innerBlocks.forEach(gaa)
    else b.innerBlocks.forEach(gaa)
  }
  blokker.forEach(gaa)
  return ut
}
