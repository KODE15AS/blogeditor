// Mellom blokktreet og markupen WordPress lagrer i `post_content`.
//
// Serialisereren skriver nøyaktig det WordPress 7.2 selv skriver for de
// samme blokkene (fasiten i fasit-wp72.json er hentet fra WordPress, se
// markup.test.ts). Da godtar blokkeditoren i wp-admin innlegget uten
// meldingen om uventet eller ugyldig innhold.
//
// Leseren er streng: en blokk, et attributt eller en klasse treet ikke
// kjenner, gir en feil i stedet for et tre. Da åpnes ikke innlegget for
// redigering, og ingenting går tapt ved neste lagring.
import { parse as wpParse } from '@wordpress/block-serialization-default-parser'
import { BILDEJUSTERINGER, TEKSTJUSTERINGER, nyId, type Avsnitt, type Bilde, type Bildejustering, type Blokk, type Galleri, type Overskrift, type Sitat, type Tekstjustering } from './tre'

// --- Fra treet til markup ---

/** Attributtene i blokk-kommentaren, slik WordPress skriver dem. */
function kommentar(navn: string, attributter: Record<string, unknown>): string {
  const rene = Object.fromEntries(Object.entries(attributter).filter(([, v]) => v !== undefined))
  if (Object.keys(rene).length === 0) return `<!-- wp:${navn} -->`
  const json = JSON.stringify(rene)
    // Som serializeAttributes i @wordpress/blocks: tegnene som kan
    // avslutte kommentaren eller leses som HTML, skrives som \u-koder.
    .replace(/--/g, '\\u002d\\u002d')
    .replace(/</g, '\\u003c')
    .replace(/>/g, '\\u003e')
    .replace(/&/g, '\\u0026')
    .replace(/\\"/g, '\\u0022')
  return `<!-- wp:${navn} ${json} -->`
}

function attributt(verdi: string): string {
  return verdi.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
}

function stilForJustering(j: Tekstjustering | undefined) {
  return j ? { typography: { textAlign: j } } : undefined
}

function avsnitt(b: Avsnitt): string {
  const klasse = b.attributes.textAlign ? ` class="has-text-align-${b.attributes.textAlign}"` : ''
  return `${kommentar('paragraph', { style: stilForJustering(b.attributes.textAlign) })}\n<p${klasse}>${b.attributes.content}</p>\n<!-- /wp:paragraph -->`
}

function overskrift(b: Overskrift): string {
  const { level, textAlign, content } = b.attributes
  const klasse = `wp-block-heading${textAlign ? ` has-text-align-${textAlign}` : ''}`
  return `${kommentar('heading', { level: level === 2 ? undefined : level, style: stilForJustering(textAlign) })}\n<h${level} class="${klasse}">${content}</h${level}>\n<!-- /wp:heading -->`
}

function bilde(b: Bilde): string {
  const a = b.attributes
  const klasser = ['wp-block-image']
  if (a.align) klasser.push(`align${a.align}`)
  if (a.sizeSlug) klasser.push(`size-${a.sizeSlug}`)
  if (a.width || a.height) klasser.push('is-resized')
  const stil: string[] = []
  if (a.aspectRatio) stil.push(`aspect-ratio:${a.aspectRatio}`)
  if (a.scale) stil.push(`object-fit:${a.scale}`)
  if (a.width) stil.push(`width:${a.width}`)
  if (a.width || a.height) stil.push(`height:${a.height ?? 'auto'}`)
  const img =
    `<img src="${attributt(a.url)}" alt="${attributt(a.alt)}"` + (a.id !== undefined ? ` class="wp-image-${a.id}"` : '') + (stil.length ? ` style="${stil.join(';')}"` : '') + '/>'
  const tekst = a.caption ? `<figcaption class="wp-element-caption">${a.caption}</figcaption>` : ''
  // Rekkefølgen er den i block.json for bildeblokken.
  const k = kommentar('image', {
    id: a.id,
    width: a.width,
    height: a.height,
    aspectRatio: a.aspectRatio,
    scale: a.scale,
    sizeSlug: a.sizeSlug,
    linkDestination: a.linkDestination,
    align: a.align,
  })
  return `${k}\n<figure class="${klasser.join(' ')}">${img}${tekst}</figure>\n<!-- /wp:image -->`
}

function galleri(b: Galleri): string {
  const a = b.attributes
  const klasser = ['wp-block-gallery']
  if (a.align) klasser.push(`align${a.align}`)
  klasser.push('has-nested-images', `columns-${a.columns ?? 'default'}`)
  if (a.imageCrop !== false) klasser.push('is-cropped')
  const tekst = a.caption ? `<figcaption class="blocks-gallery-caption wp-element-caption">${a.caption}</figcaption>` : ''
  const k = kommentar('gallery', { columns: a.columns, imageCrop: a.imageCrop === false ? false : undefined, linkTo: a.linkTo, align: a.align })
  return `${k}\n<figure class="${klasser.join(' ')}">${b.innerBlocks.map(bilde).join('\n\n')}${tekst}</figure>\n<!-- /wp:gallery -->`
}

function sitat(b: Sitat): string {
  const kilde = b.attributes.citation ? `<cite>${b.attributes.citation}</cite>` : ''
  return `<!-- wp:quote -->\n<blockquote class="wp-block-quote">${b.innerBlocks.map(avsnitt).join('\n\n')}${kilde}</blockquote>\n<!-- /wp:quote -->`
}

export function skrivBlokk(b: Blokk): string {
  switch (b.name) {
    case 'core/paragraph':
      return avsnitt(b)
    case 'core/heading':
      return overskrift(b)
    case 'core/image':
      return bilde(b)
    case 'core/gallery':
      return galleri(b)
    case 'core/quote':
      return sitat(b)
  }
}

/** Markupen WordPress lagrer for disse blokkene. */
export function skrivMarkup(blokker: Blokk[]): string {
  return blokker.map(skrivBlokk).join('\n\n')
}

// --- Fra markup til treet ---

type Raa = { blockName: string | null; attrs: Record<string, unknown> | null; innerBlocks: Raa[]; innerHTML: string }

/** Det leseren ikke kjenner. Samles, så brukeren får se alt på en gang. */
class Ukjent extends Error {}

function bare(hva: string, obj: Record<string, unknown>, tillatt: string[]) {
  for (const n of Object.keys(obj)) if (!tillatt.includes(n)) throw new Ukjent(`${hva} har «${n}», som Blogeditor ikke kjenner`)
}

function element(html: string, hva: string): Element {
  const dok = new DOMParser().parseFromString(`<body>${html.trim()}</body>`, 'text/html')
  if (dok.body.childNodes.length !== 1 || !dok.body.firstElementChild) throw new Ukjent(`${hva} har en oppbygning Blogeditor ikke kjenner`)
  return dok.body.firstElementChild
}

/**
 * Teksten inne i en tagg, slik den står i markupen. `innerHTML` fra
 * DOM-en skriver tegn om (`>` blir `&gt;`), og da er ikke lesingen
 * tapsfri.
 */
function indre(html: string, tagg: string, hva: string): string {
  const m = new RegExp(`<${tagg}\\b[^>]*>([\\s\\S]*)</${tagg}>`).exec(html)
  if (!m) throw new Ukjent(`${hva} har en oppbygning Blogeditor ikke kjenner`)
  return m[1]
}

function klasser(el: Element): string[] {
  return (el.getAttribute('class') ?? '').split(/\s+/).filter(Boolean)
}

function bareAttributter(el: Element, hva: string, tillatt: string[]) {
  for (const a of Array.from(el.attributes)) if (!tillatt.includes(a.name)) throw new Ukjent(`${hva} har attributtet «${a.name}», som Blogeditor ikke kjenner`)
}

/** Tekstjusteringen: `style.typography.textAlign`, eller `align` og `textAlign` fra eldre WordPress. */
function tekstjustering(attrs: Record<string, unknown>, hva: string): Tekstjustering | undefined {
  let j = attrs.align ?? attrs.textAlign
  const stil = attrs.style as Record<string, unknown> | undefined
  if (stil !== undefined) {
    bare(`${hva} (style)`, stil, ['typography'])
    const typografi = stil.typography as Record<string, unknown>
    bare(`${hva} (typography)`, typografi, ['textAlign'])
    j = typografi.textAlign
  }
  if (j === undefined) return undefined
  if (!TEKSTJUSTERINGER.includes(j as Tekstjustering)) throw new Ukjent(`${hva} har justeringen «${String(j)}»`)
  return j as Tekstjustering
}

function lesAvsnitt(r: Raa): Avsnitt {
  const attrs = r.attrs ?? {}
  bare('Et avsnitt', attrs, ['align', 'style'])
  const el = element(r.innerHTML, 'Et avsnitt')
  if (el.tagName !== 'P') throw new Ukjent('Et avsnitt har en oppbygning Blogeditor ikke kjenner')
  bareAttributter(el, 'Et avsnitt', ['class'])
  const textAlign = tekstjustering(attrs, 'Et avsnitt')
  for (const k of klasser(el)) if (k !== `has-text-align-${textAlign}`) throw new Ukjent(`Et avsnitt har klassen «${k}»`)
  return { id: nyId(), name: 'core/paragraph', attributes: { content: indre(r.innerHTML, 'p', 'Et avsnitt'), ...(textAlign && { textAlign }) } }
}

function lesOverskrift(r: Raa): Overskrift {
  const attrs = r.attrs ?? {}
  bare('En overskrift', attrs, ['level', 'textAlign', 'style'])
  const level = (attrs.level as number | undefined) ?? 2
  const el = element(r.innerHTML, 'En overskrift')
  if (![1, 2, 3, 4, 5, 6].includes(level) || el.tagName !== `H${level}`) throw new Ukjent('En overskrift har et nivå Blogeditor ikke kjenner')
  bareAttributter(el, 'En overskrift', ['class'])
  const textAlign = tekstjustering(attrs, 'En overskrift')
  for (const k of klasser(el)) if (k !== 'wp-block-heading' && k !== `has-text-align-${textAlign}`) throw new Ukjent(`En overskrift har klassen «${k}»`)
  return { id: nyId(), name: 'core/heading', attributes: { content: indre(r.innerHTML, `h${level}`, 'En overskrift'), level, ...(textAlign && { textAlign }) } }
}

function bildejustering(verdi: unknown, hva: string): Bildejustering | undefined {
  if (verdi === undefined) return undefined
  if (!BILDEJUSTERINGER.includes(verdi as Bildejustering)) throw new Ukjent(`${hva} har justeringen «${String(verdi)}»`)
  return verdi as Bildejustering
}

function lesBilde(r: Raa): Bilde {
  const attrs = r.attrs ?? {}
  bare('Et bilde', attrs, ['id', 'width', 'height', 'aspectRatio', 'scale', 'sizeSlug', 'linkDestination', 'align'])
  const figur = element(r.innerHTML, 'Et bilde')
  const barn = Array.from(figur.children)
  const img = barn[0]
  const tekst = barn[1]
  if (figur.tagName !== 'FIGURE' || !img || img.tagName !== 'IMG' || barn.length > 2 || (tekst && tekst.tagName !== 'FIGCAPTION')) {
    throw new Ukjent(img?.tagName === 'A' ? 'Et bilde har en lenke, som Blogeditor ikke kjenner' : 'Et bilde har en oppbygning Blogeditor ikke kjenner')
  }
  bareAttributter(figur, 'Et bilde', ['class'])
  bareAttributter(img, 'Et bilde', ['src', 'alt', 'class', 'style'])
  const align = bildejustering(attrs.align, 'Et bilde')
  const a: Bilde['attributes'] = { url: img.getAttribute('src') ?? '', alt: img.getAttribute('alt') ?? '', caption: tekst ? indre(r.innerHTML, 'figcaption', 'Et bilde') : '' }
  if (attrs.id !== undefined) a.id = Number(attrs.id)
  if (align) a.align = align
  if (attrs.sizeSlug !== undefined) a.sizeSlug = String(attrs.sizeSlug)
  if (attrs.width !== undefined) a.width = String(attrs.width)
  if (attrs.height !== undefined) {
    if (attrs.height !== 'auto') throw new Ukjent('Et bilde har en fast høyde, som Blogeditor ikke kjenner')
    a.height = 'auto'
  }
  if (attrs.aspectRatio !== undefined) a.aspectRatio = String(attrs.aspectRatio)
  if (attrs.scale !== undefined) {
    if (attrs.scale !== 'cover' && attrs.scale !== 'contain') throw new Ukjent(`Et bilde har tilpasningen «${String(attrs.scale)}»`)
    a.scale = attrs.scale
  }
  if (attrs.linkDestination !== undefined) {
    if (attrs.linkDestination !== 'none') throw new Ukjent('Et bilde har en lenke, som Blogeditor ikke kjenner')
    a.linkDestination = 'none'
  }
  const ventet = ['wp-block-image', a.align && `align${a.align}`, a.sizeSlug && `size-${a.sizeSlug}`, (a.width || a.height) && 'is-resized']
  for (const k of klasser(figur)) if (!ventet.includes(k)) throw new Ukjent(`Et bilde har klassen «${k}»`)
  for (const k of klasser(img)) if (k !== `wp-image-${a.id}`) throw new Ukjent(`Et bilde har klassen «${k}»`)
  return { id: nyId(), name: 'core/image', attributes: a }
}

function lesGalleri(r: Raa): Galleri {
  const attrs = r.attrs ?? {}
  bare('Et galleri', attrs, ['columns', 'imageCrop', 'linkTo', 'align'])
  if (attrs.linkTo !== undefined && attrs.linkTo !== 'none') throw new Ukjent('Et galleri har lenker på bildene, som Blogeditor ikke kjenner')
  const figur = element(r.innerHTML, 'Et galleri')
  const tekst = figur.firstElementChild
  if (figur.tagName !== 'FIGURE' || figur.children.length > 1 || (tekst && tekst.tagName !== 'FIGCAPTION')) throw new Ukjent('Et galleri har en oppbygning Blogeditor ikke kjenner')
  const a: Galleri['attributes'] = { caption: tekst ? indre(r.innerHTML, 'figcaption', 'Et galleri') : '' }
  const align = bildejustering(attrs.align, 'Et galleri')
  if (attrs.columns !== undefined) a.columns = Number(attrs.columns)
  if (attrs.imageCrop === false) a.imageCrop = false
  if (attrs.linkTo !== undefined) a.linkTo = 'none'
  if (align) a.align = align
  const ventet = ['wp-block-gallery', a.align && `align${a.align}`, 'has-nested-images', `columns-${a.columns ?? 'default'}`, a.imageCrop !== false && 'is-cropped']
  for (const k of klasser(figur)) if (!ventet.includes(k)) throw new Ukjent(`Et galleri har klassen «${k}»`)
  const bilder = r.innerBlocks.map((b) => {
    if (b.blockName !== 'core/image') throw new Ukjent(`Et galleri inneholder «${b.blockName}», som Blogeditor ikke kjenner der`)
    return lesBilde(b)
  })
  return { id: nyId(), name: 'core/gallery', attributes: a, innerBlocks: bilder }
}

function lesSitat(r: Raa): Sitat {
  bare('Et sitat', r.attrs ?? {}, [])
  const el = element(r.innerHTML, 'Et sitat')
  const kilde = el.firstElementChild
  if (el.tagName !== 'BLOCKQUOTE' || el.children.length > 1 || (kilde && kilde.tagName !== 'CITE')) throw new Ukjent('Et sitat har en oppbygning Blogeditor ikke kjenner')
  for (const k of klasser(el)) if (k !== 'wp-block-quote') throw new Ukjent(`Et sitat har klassen «${k}»`)
  const avsnitt = r.innerBlocks.map((b) => {
    if (b.blockName !== 'core/paragraph') throw new Ukjent(`Et sitat inneholder «${b.blockName}», som Blogeditor ikke kjenner der`)
    return lesAvsnitt(b)
  })
  return { id: nyId(), name: 'core/quote', attributes: { citation: kilde ? indre(r.innerHTML, 'cite', 'Et sitat') : '' }, innerBlocks: avsnitt }
}

const NAVN: Record<string, string> = {
  'core/list': 'en liste',
  'core/separator': 'en skillelinje',
  'core/table': 'en tabell',
  'core/html': 'egen HTML',
  'core/embed': 'en innebygging',
  'core/columns': 'kolonner',
  'core/group': 'en gruppe',
  'core/buttons': 'knapper',
  'core/video': 'en video',
  'core/code': 'en kodeblokk',
}

export type Lest = { blokker: Blokk[]; ukjent: [] } | { blokker: null; ukjent: string[] }

/**
 * Treet for markupen i et innlegg. `ukjent` sier hva som hindrer
 * redigering, når noe gjør det.
 */
export function lesMarkup(markup: string): Lest {
  const blokker: Blokk[] = []
  const ukjent: string[] = []
  for (const r of wpParse(markup) as Raa[]) {
    try {
      if (r.blockName === null) {
        if (r.innerHTML.trim()) throw new Ukjent('Innlegget har innhold som ikke er blokker (klassisk editor)')
      } else if (r.blockName === 'core/paragraph') blokker.push(lesAvsnitt(r))
      else if (r.blockName === 'core/heading') blokker.push(lesOverskrift(r))
      else if (r.blockName === 'core/image') blokker.push(lesBilde(r))
      else if (r.blockName === 'core/gallery') blokker.push(lesGalleri(r))
      else if (r.blockName === 'core/quote') blokker.push(lesSitat(r))
      else throw new Ukjent(`Innlegget har ${NAVN[r.blockName] ?? `blokken «${r.blockName}»`}, som Blogeditor ikke kjenner`)
    } catch (e) {
      if (!(e instanceof Ukjent)) throw e
      if (!ukjent.includes(e.message)) ukjent.push(e.message)
    }
  }
  return ukjent.length ? { blokker: null, ukjent } : { blokker, ukjent: [] }
}
