// De to sporene under «Aktuelt» på kode15.no. Et spor er en kategori i
// WordPress, kjent igjen på adressen (slug), som temaet på kode15.no også
// bruker. Finnes kategorien ikke, lages den første gang den trengs.
import { kall } from '../api'
import { lager } from './lager.svelte'
import { nyKategori, type Kategori } from './wp'

export const SPOR = [
  { slug: 'kommende-arrangementer', navn: 'Kommende arrangementer', nytt: 'Nytt arrangement', tid: 'fremtid' },
  { slug: 'pa-huset', navn: 'På huset', nytt: 'Nytt innlegg i På huset', tid: 'fortid' },
] as const

export type Spor = (typeof SPOR)[number]

/** «fra fremtid til fortid», eller omvendt. */
export function tidsbytte(fra: Spor, til: Spor): string {
  return `fra ${fra.tid} til ${til.tid}`
}

/** Oppdraget til Redaktøren når innlegget som er åpent, har byttet spor. */
export function omskriving(fra: Spor, til: Spor, nytt: boolean): string {
  const hva = nytt
    ? `Innlegget som er åpent, er et nytt innlegg i «${til.navn}», laget fra et innlegg i «${fra.navn}».`
    : `Innlegget som er åpent, er flyttet fra «${fra.navn}» til «${til.navn}».`
  const hvordan =
    til.tid === 'fortid'
      ? 'Skriv det om fra fremtid til fortid, så det forteller hva som skjedde, og ikke inviterer til noe som skal skje.'
      : 'Skriv det om fra fortid til fremtid, så det inviterer til noe som skal skje, og ikke forteller hva som skjedde.'
  return `${hva} ${hvordan} Rett tittelen og utdraget også. Behold fakta, navn og bildene. Det du ikke vet, som hvordan det gikk eller en ny dato, finner du ikke på: skriv en tydelig plassholder i hakeparentes, og si fra om den. Lagre ikke: skribenten ser over og lagrer selv.`
}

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

/**
 * Flytter innlegget som er åpent, til `til`, eller lager et nytt innlegg
 * fra det der (`forgren`). Bytter sporet og `skrivOm` er valgt, får
 * Redaktøren oppdraget å skrive teksten om i en ny samtale. Svarer med
 * det skribenten skal få vite. Ingenting lagres i WordPress.
 */
export async function tilSpor(hva: 'flytt' | 'forgren', til: Spor, skrivOm: boolean): Promise<{ melding: string; feil?: boolean }> {
  const fra = sporFor(lager.felter.kategorier, lager.kategoriliste)
  const publisert = lager.felter.status === 'publish'
  const kategorier = await medSpor(lager.felter.kategorier, til)
  if (hva === 'flytt') lager.sett({ kategorier })
  else await lager.forgren(kategorier)
  const gjort = hva === 'flytt' ? `Innlegget er flyttet til «${til.navn}».` : `Nytt innlegg i «${til.navn}», laget fra det forrige.`
  if (fra && fra.slug !== til.slug && skrivOm) {
    try {
      await kall('POST', '/api/oppdrag', { tekst: omskriving(fra, til, hva === 'forgren'), modus: 'redaktor' })
      window.dispatchEvent(new Event('blogeditor-vis-samtale'))
      return { melding: `${gjort} Redaktøren skriver det om ${tidsbytte(fra, til)} i samtalen. Se over før du lagrer.` }
    } catch (e) {
      return { melding: `${gjort} Redaktøren fikk ikke oppdraget: ${(e as Error).message}`, feil: true }
    }
  }
  return { melding: `${gjort} ${hva === 'flytt' && publisert ? 'Trykk «Oppdater» når du er klar.' : 'Lagre når du er klar.'}` }
}

/** Kategorien til sporet, laget i WordPress hvis den ikke finnes. */
export async function kategoriFor(s: Spor): Promise<Kategori> {
  const finnes = lager.kategoriliste.find((k) => k.slug === s.slug)
  if (finnes) return finnes
  const k = await nyKategori(s.navn, s.slug)
  lager.kategoriliste = [...lager.kategoriliste, k].sort((a, b) => a.navn.localeCompare(b.navn, 'nb'))
  return k
}
