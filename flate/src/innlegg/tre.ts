// Blokktreet: innlegget slik det lagres og slik agentene ser det. Det
// følger blokkene i WordPress (`name` og `attributes` er de WordPress
// bruker), med fem blokker: avsnitt, overskrift, bilde, galleri og sitat.
//
// Teksten i en blokk (`content`, `caption`, `citation`) er HTML slik
// WordPress skriver rik tekst: <strong>, <em>, <a> og <br>.

export type Tekstjustering = 'left' | 'center' | 'right'
export type Bildejustering = 'left' | 'center' | 'right' | 'wide' | 'full'

export type Avsnitt = {
  id: string
  name: 'core/paragraph'
  attributes: { content: string; textAlign?: Tekstjustering }
}

export type Overskrift = {
  id: string
  name: 'core/heading'
  attributes: { content: string; level: number; textAlign?: Tekstjustering }
}

export type Bilde = {
  id: string
  name: 'core/image'
  attributes: {
    /** Id-en til bildet i mediebiblioteket. Mangler for et bilde som ligger et annet sted. */
    id?: number
    url: string
    alt: string
    caption: string
    align?: Bildejustering
    /** Størrelsen WordPress har laget: thumbnail, medium, large eller full. */
    sizeSlug?: string
    /** Bredden bildet vises i, for eksempel «320px». */
    width?: string
    height?: 'auto'
    /** Utsnittet: «16/9», «4/3», «1» … Bildet fyller utsnittet (`scale`). */
    aspectRatio?: string
    scale?: 'cover' | 'contain'
    linkDestination?: 'none'
  }
}

export type Galleri = {
  id: string
  name: 'core/gallery'
  attributes: {
    columns?: number
    caption: string
    /** Usann: bildene beholder formatet sitt. Ellers beskjæres de like høye. */
    imageCrop?: boolean
    linkTo?: 'none'
    align?: Bildejustering
  }
  innerBlocks: Bilde[]
}

export type Sitat = {
  id: string
  name: 'core/quote'
  attributes: { citation: string }
  innerBlocks: Avsnitt[]
}

export type Blokk = Avsnitt | Overskrift | Bilde | Galleri | Sitat

export const TEKSTJUSTERINGER: Tekstjustering[] = ['left', 'center', 'right']
export const BILDEJUSTERINGER: Bildejustering[] = ['left', 'center', 'right', 'wide', 'full']

/** En ny id for en blokk. Den gjelder i Blogeditor, og lagres ikke i WordPress. */
export function nyId(): string {
  const tall = new Uint32Array(2)
  crypto.getRandomValues(tall)
  return 'b' + (tall[0].toString(36) + tall[1].toString(36)).slice(0, 8)
}

/** Alle blokkene i treet, også bildene i et galleri og avsnittene i et sitat. */
export function alle(blokker: Blokk[]): Blokk[] {
  const ut: Blokk[] = []
  for (const b of blokker) {
    ut.push(b)
    if (b.name === 'core/gallery' || b.name === 'core/quote') ut.push(...b.innerBlocks)
  }
  return ut
}
