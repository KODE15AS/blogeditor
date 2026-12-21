// De to sporene under «Aktuelt» på kode15.no. Et spor er en kategori i
// WordPress, kjent igjen på adressen (slug), som temaet på kode15.no også
// bruker. Finnes kategorien ikke, lages den første gang den trengs.
import { lager } from './lager.svelte'
import { nyKategori, type Kategori } from './wp'

export const SPOR = [
  { slug: 'kommende-arrangementer', navn: 'Kommende arrangementer', nytt: 'Nytt arrangement' },
  { slug: 'pa-huset', navn: 'På huset', nytt: 'Nytt innlegg i På huset' },
] as const

export type Spor = (typeof SPOR)[number]

/** Sporet til et innlegg, ut fra kategoriene det har. */
export function sporFor(kategorier: number[], liste: Kategori[]): Spor | null {
  for (const s of SPOR) {
    const k = liste.find((x) => x.slug === s.slug)
    if (k && kategorier.includes(k.id)) return s
  }
  return null
}

/** Standardkategorien i WordPress. Den fjernes når innlegget får et spor. */
export function erStandard(k: Kategori): boolean {
  return k.slug === 'uncategorized' || k.slug === 'ukategorisert'
}

/** Kategoriene med `s` som spor: det andre sporet og standarden byttes ut. */
export async function medSpor(kategorier: number[], s: Spor): Promise<number[]> {
  const k = await kategoriFor(s)
  const ut = new Set(lager.kategoriliste.filter((x) => erStandard(x) || SPOR.some((y) => y.slug === x.slug)).map((x) => x.id))
  return [k.id, ...kategorier.filter((id) => !ut.has(id))]
}

/**
 * Et nytt innlegg i sporet. Nye innlegg lages bare slik: et innlegg uten
 * spor kan ikke lagres (`lager.hindrer`).
 */
export async function nyttISpor(s: Spor) {
  lager.nytt()
  // Ikke en endring: et nytt innlegg ingen har skrevet i, lagres ikke.
  lager.felter = { ...lager.felter, kategorier: await medSpor([], s) }
}

/** Kategorien til sporet, laget i WordPress hvis den ikke finnes. */
export async function kategoriFor(s: Spor): Promise<Kategori> {
  const finnes = lager.kategoriliste.find((k) => k.slug === s.slug)
  if (finnes) return finnes
  const k = await nyKategori(s.navn, s.slug)
  lager.kategoriliste = [...lager.kategoriliste, k].sort((a, b) => a.navn.localeCompare(b.navn, 'nb'))
  return k
}
