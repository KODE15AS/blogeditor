// WordPress, gjennom tjeneren (`/api/wp/…`, se tjener/src/wp.rs).
// WordPress er fasit for innleggene og bildene.
import type { Tittelstil } from './adapter'
import { forbered } from './forbered'

export type Bildestorrelse = { url: string; bredde: number; hoyde: number }

/** Et bilde i mediebiblioteket. */
export type Media = {
  id: number
  /** Bildet i full størrelse. */
  url: string
  alt: string
  bredde: number
  hoyde: number
  /** Størrelsene WordPress har laget: thumbnail, medium, large … */
  storrelser: Record<string, Bildestorrelse>
}

export type Status = 'draft' | 'publish' | 'future' | 'pending' | 'private'

/** Stilen på tittelen, lagret på innlegget. Broen registrerer feltene (blogeditor-bro.php). */
const JUSTERING = 'blogeditor_tittel_justering'
const STORRELSE = 'blogeditor_tittel_storrelse'

/** Et innlegg slik WordPress har det, til redigering. */
export type WpInnlegg = {
  id: number
  status: Status
  tittel: string
  tittelstil: Tittelstil
  markup: string
  utdrag: string
  kategorier: number[]
  fremhevet: number
  slug: string
  lenke: string
  /** Når innlegget sist ble endret i WordPress (UTC). */
  endret: string
}

export type IListe = { id: number; status: Status; tittel: string; endret: string; lenke: string; kategorier: number[] }
export type Kategori = { id: number; navn: string; slug: string }
export type Meg = { id: number; navn: string; kanPublisere: boolean; kanLasteOpp: boolean }

/** En feil fra WordPress eller fra veien dit, med en melding brukeren kan lese. */
export class WpFeil extends Error {
  constructor(
    melding: string,
    public status: number,
  ) {
    super(melding)
  }
}

async function wp<T>(metode: string, sti: string, kropp?: unknown, hoder: Record<string, string> = {}): Promise<T> {
  const fil = kropp instanceof Blob
  let svar: Response
  try {
    svar = await fetch(`/api/wp/${sti}`, {
      method: metode,
      headers: { ...(kropp !== undefined && !fil ? { 'Content-Type': 'application/json' } : {}), ...hoder },
      body: kropp === undefined ? undefined : fil ? kropp : JSON.stringify(kropp),
    })
  } catch {
    throw new WpFeil('Fikk ikke kontakt med Blogeditor.', 0)
  }
  const tekst = await svar.text()
  let data: any = null
  try {
    data = tekst ? JSON.parse(tekst) : null
  } catch {
    /* ikke JSON */
  }
  if (!svar.ok) {
    // «feil» kommer fra tjeneren, «message» fra WordPress.
    const melding = data?.feil ?? (data?.message ? `WordPress: ${String(data.message).replace(/<[^>]*>/g, '')}` : `WordPress svarte ${svar.status}.`)
    throw new WpFeil(melding, svar.status)
  }
  return data as T
}

function media(m: any): Media {
  const d = m.media_details ?? {}
  const storrelser: Record<string, Bildestorrelse> = {}
  for (const [navn, s] of Object.entries<any>(d.sizes ?? {})) storrelser[navn] = { url: s.source_url, bredde: s.width, hoyde: s.height }
  return { id: m.id, url: m.source_url, alt: m.alt_text ?? '', bredde: d.width ?? 0, hoyde: d.height ?? 0, storrelser }
}

/**
 * Størrelsen et bilde settes inn med: «large» når WordPress har laget
 * den, ellers hele bildet. Det samme valget som blokkeditoren gjør.
 */
export function standardstorrelse(m: Media): { sizeSlug: string; url: string } {
  return m.storrelser.large ? { sizeSlug: 'large', url: m.storrelser.large.url } : { sizeSlug: 'full', url: m.url }
}

const BILDER = ['image/jpeg', 'image/png', 'image/gif', 'image/webp', 'image/avif']
export const MAKS_BILDE = 64 * 1024 * 1024

/**
 * Laster et bilde opp til mediebiblioteket. En fil fra skribenten gjøres
 * klar først (forbered.ts). Et bilde Blogeditor har regnet ut selv, er
 * det alt, og sendes med `somDetEr`.
 */
export async function lastOppBilde(inn: File, somDetEr = false): Promise<Media> {
  if (!BILDER.includes(inn.type)) throw new WpFeil(`«${inn.name}» er ikke et bilde Blogeditor kan bruke (JPEG, PNG, GIF, WebP eller AVIF).`, 0)
  const fil = somDetEr ? inn : await forbered(inn)
  if (fil.size > MAKS_BILDE) throw new WpFeil(`«${fil.name}» er for stort. Blogeditor tar imot bilder opp til 64 MB.`, 0)
  // Filnavnet står i en overskrift, som bare tar ASCII.
  const navn = fil.name.normalize('NFKD').replace(/[^\x20-\x7e]/g, '').replace(/["\\]/g, '') || 'bilde'
  return media(await wp('POST', 'media', fil, { 'Content-Type': fil.type, 'Content-Disposition': `attachment; filename="${navn}"` }))
}

export async function hentMedia(id: number): Promise<Media> {
  return media(await wp('GET', `media/${id}`))
}

/** Bildene i mediebiblioteket, de nyeste først. */
export async function mediebibliotek(sok = ''): Promise<Media[]> {
  const liste = await wp<any[]>('GET', `media?media_type=image&per_page=40&orderby=date&order=desc${sok ? `&search=${encodeURIComponent(sok)}` : ''}`)
  return liste.map(media)
}

/** Alt-teksten ligger også på bildet i mediebiblioteket, så den følger bildet. */
export async function settAlt(id: number, alt: string): Promise<void> {
  await wp('POST', `media/${id}`, { alt_text: alt })
}

export type Bildeendring = {
  /** Med klokka, i grader. */
  roter: 0 | 90 | 180 | 270
  /** Speilvendt, venstre mot høyre. */
  vannrett: boolean
  /** Snudd, opp mot ned. */
  loddrett: boolean
  /** I prosent av bildet etter speilvending og rotering. `null`: hele bildet. */
  utsnitt: { x: number; y: number; bredde: number; hoyde: number } | null
}

/**
 * Roterer, speilvender og beskjærer et bilde. WordPress lager et nytt
 * bilde, og det gamle står urørt i mediebiblioteket.
 */
export async function rediger(m: Media, e: Bildeendring): Promise<Media> {
  // WordPress gjør endringene i denne rekkefølgen, uansett rekkefølgen i lista.
  const modifiers: unknown[] = []
  if (e.vannrett || e.loddrett) modifiers.push({ type: 'flip', args: { flip: { horizontal: e.vannrett, vertical: e.loddrett } } })
  if (e.roter) modifiers.push({ type: 'rotate', args: { angle: e.roter } })
  if (e.utsnitt) modifiers.push({ type: 'crop', args: { left: e.utsnitt.x, top: e.utsnitt.y, width: e.utsnitt.bredde, height: e.utsnitt.hoyde } })
  return media(await wp('POST', `media/${m.id}/edit`, { src: m.url, modifiers }))
}

function tittelstil(meta: any): Tittelstil {
  const s: Tittelstil = {}
  if (meta?.[JUSTERING] === 'center' || meta?.[JUSTERING] === 'right') s.justering = meta[JUSTERING]
  if (Number(meta?.[STORRELSE]) > 0) s.storrelse = Number(meta[STORRELSE])
  return s
}

function innlegg(p: any): WpInnlegg {
  return {
    id: p.id,
    status: p.status,
    tittel: p.title?.raw ?? '',
    tittelstil: tittelstil(p.meta),
    markup: p.content?.raw ?? '',
    utdrag: p.excerpt?.raw ?? '',
    kategorier: p.categories ?? [],
    fremhevet: p.featured_media ?? 0,
    slug: p.slug ?? '',
    lenke: p.link ?? '',
    endret: p.modified_gmt ?? '',
  }
}

const LISTEFELT = 'id,status,title,modified_gmt,link,categories'
const iListe = (p: any): IListe => ({ id: p.id, status: p.status, tittel: p.title?.raw ?? '', endret: p.modified_gmt ?? '', lenke: p.link ?? '', kategorier: p.categories ?? [] })

/** Innleggene, de sist endrede først. Utkast og publiserte. */
export async function innleggene(sok = ''): Promise<IListe[]> {
  const liste = await wp<any[]>(
    'GET',
    `posts?context=edit&status=draft,publish,future,pending,private&per_page=50&orderby=modified&order=desc&_fields=${LISTEFELT}${sok ? `&search=${encodeURIComponent(sok)}` : ''}`,
  )
  return liste.map(iListe)
}

export async function hentInnlegg(id: number): Promise<WpInnlegg> {
  return innlegg(await wp('GET', `posts/${id}?context=edit`))
}

/** Når innlegget sist ble endret i WordPress (UTC), uten resten av innlegget. */
export async function endretI(id: number): Promise<string> {
  const p = await wp<any>('GET', `posts/${id}?context=edit&_fields=modified_gmt`)
  return p.modified_gmt ?? ''
}

/** Navnet på den som sist lagret innlegget, når WordPress har en revisjon. */
export async function sistLagretAv(id: number): Promise<string> {
  const r = await wp<any[]>('GET', `posts/${id}/revisions?per_page=1&_fields=author`)
  if (!r[0]?.author) return ''
  const u = await wp<any>('GET', `users/${r[0].author}?_fields=name`)
  return u.name ?? ''
}

export type Lagres = { tittel: string; tittelstil: Tittelstil; markup: string; utdrag: string; kategorier: number[]; fremhevet: number; slug?: string; status: Status }

/** Lagrer innlegget i WordPress. Uten id lages et nytt. */
export async function lagreInnlegg(id: number | null, l: Lagres): Promise<WpInnlegg> {
  const kropp: Record<string, unknown> = {
    title: l.tittel,
    content: l.markup,
    excerpt: l.utdrag,
    featured_media: l.fremhevet,
    status: l.status,
    meta: { [JUSTERING]: l.tittelstil.justering ?? '', [STORRELSE]: l.tittelstil.storrelse ?? 0 },
  }
  if (l.kategorier.length) kropp.categories = l.kategorier
  if (l.slug) kropp.slug = l.slug
  return innlegg(await wp('POST', id === null ? 'posts?context=edit' : `posts/${id}?context=edit`, kropp))
}

/** Gjør et publisert innlegg om til utkast. Bare statusen endres. */
export async function avpubliser(id: number): Promise<WpInnlegg> {
  return innlegg(await wp('POST', `posts/${id}?context=edit`, { status: 'draft' }))
}

/**
 * Legger innlegget i papirkurven i WordPress. Der ligger det til
 * WordPress tømmer den (`PAPIRKURV_DAGER`), og kan hentes tilbake.
 * Sletting for godt slipper ikke tjeneren gjennom (wp.rs, `force`).
 */
export async function tilPapirkurven(id: number): Promise<void> {
  await wp('DELETE', `posts/${id}`)
}

/** Så lenge ligger et innlegg i papirkurven før WordPress sletter det for godt (EMPTY_TRASH_DAYS). */
export const PAPIRKURV_DAGER = 30

/** Innleggene i papirkurven, de sist slettede først. */
export async function papirkurven(): Promise<IListe[]> {
  const liste = await wp<any[]>('GET', `posts?context=edit&status=trash&per_page=50&orderby=modified&order=desc&_fields=${LISTEFELT}`)
  return liste.map(iListe)
}

/**
 * Henter et innlegg tilbake fra papirkurven, som `status`. WordPress gir
 * det adressen det hadde. Som «publish» er det synlig igjen med en gang.
 */
export async function hentTilbake(id: number, status: Status = 'draft'): Promise<WpInnlegg> {
  const p = innlegg(await wp('POST', `posts/${id}?context=edit`, { status }))
  // Et utkast som aldri hadde en adresse, får «__trashed» som adresse i
  // papirkurven, og WordPress lar den stå. Tom adresse: WordPress lager
  // den av tittelen når innlegget publiseres.
  if (!/^__trashed(-\d+)?$/.test(p.slug)) return p
  return innlegg(await wp('POST', `posts/${id}?context=edit`, { slug: '' }))
}

export async function kategorier(): Promise<Kategori[]> {
  const liste = await wp<any[]>('GET', 'categories?per_page=100&orderby=name&_fields=id,name,slug')
  return liste.map((k) => ({ id: k.id, navn: String(k.name).replace(/&amp;/g, '&'), slug: k.slug ?? '' }))
}

export async function nyKategori(navn: string, slug?: string): Promise<Kategori> {
  const k = await wp<any>('POST', 'categories', slug ? { name: navn, slug } : { name: navn })
  return { id: k.id, navn: String(k.name).replace(/&amp;/g, '&'), slug: k.slug ?? '' }
}

/** Brukeren i WordPress som den innloggede personen er. */
export async function meg(): Promise<Meg> {
  const m = await wp<any>('GET', 'users/me?context=edit')
  const kan = m.capabilities ?? {}
  return { id: m.id, navn: m.name, kanPublisere: !!kan.publish_posts, kanLasteOpp: !!kan.upload_files }
}
