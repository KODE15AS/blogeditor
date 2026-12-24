// Sletting av innlegg. Å slette er å legge innlegget i papirkurven i
// WordPress: det kan angres med en gang, og hentes tilbake fra
// papirkurven i lista «Innlegg» så lenge WordPress har det. Sletting for
// godt finnes ikke i Blogeditor (tjener/src/wp.rs stenger `force`).
//
// Bare skribenten sletter. Agentene har ikke noe verktøy for det.
import type { Meld } from '../api'
import { lager, type Forslag } from './lager.svelte'
import { hentTilbake, PAPIRKURV_DAGER, tilPapirkurven, type Status } from './wp'

export type Slettes = { id: number; status: Status; tittel: string }

const navn = (p: { tittel: string }) => `«${p.tittel || 'Uten tittel'}»`

/** Det skribenten skal vite før innlegget slettes. */
export function advarsel(status: Status | 'ny', ulagret: boolean): string[] {
  if (status === 'ny') return ['Innlegget er ikke lagret i WordPress, og kan ikke hentes tilbake.']
  const synlig = status === 'publish'
  return [
    synlig ? 'Innlegget forsvinner fra nettstedet med en gang.' : '',
    `Det ligger i papirkurven i ${PAPIRKURV_DAGER} dager, og kan hentes tilbake under «Innlegg».`,
    ulagret ? 'Endringene som ikke er lagret i WordPress, går tapt.' : '',
  ].filter(Boolean)
}

/**
 * Legger innlegget i papirkurven, og tilbyr «Angre» i meldingen.
 * `etter` kalles når noe er endret, så lista kan hentes på nytt.
 */
export async function slettInnlegg(p: Slettes, meld: Meld, etter: () => void = () => {}) {
  // Angres slettingen av et forslag, er det fortsatt et forslag.
  const forslag = lager.felter.wpId === p.id ? (lager.felter.forslag ?? null) : null
  await tilPapirkurven(p.id)
  const varAapent = await lager.slettet(`wp-${p.id}`)
  etter()
  meld(`${navn(p)} er slettet${p.status === 'publish' ? ', og vises ikke lenger på nettstedet' : ''}. Det ligger i papirkurven i ${PAPIRKURV_DAGER} dager.`, false, {
    tekst: 'Angre',
    utfor: () => tilbake(p, p.status, meld, etter, varAapent, forslag),
  })
}

/**
 * Henter innlegget tilbake fra papirkurven som `status`. «Angre» gir det
 * statusen det hadde. Fra papirkurven kommer det tilbake som utkast, så
 * ingenting blir synlig uten at noen publiserer det. `aapne`: innlegget
 * sto i editoren da det ble slettet, og åpnes igjen om editoren er tom.
 */
export async function tilbake(p: { id: number; tittel: string }, status: Status, meld: Meld, etter: () => void = () => {}, aapne = false, forslag: Forslag | null = null) {
  try {
    const ny = await hentTilbake(p.id, status)
    etter()
    if (aapne && lager.tomt) {
      await lager.aapneWp(p.id).catch(() => null)
      if (forslag && lager.felter.wpId === p.id && ny.status !== 'publish') await lager.settForslag(forslag)
    }
    meld(`${navn(p)} er hentet tilbake${ny.status === 'publish' ? ', og er publisert igjen' : ny.status === 'draft' ? ' som utkast' : ''}.`)
  } catch (e) {
    meld(`Fikk ikke hentet ${navn(p)} tilbake: ${(e as Error).message}`, true)
  }
}

/** Sletter et innlegg som bare finnes hos Blogeditor. Det kan ikke angres. */
export async function slettKopi(nokkel: string, tittel: string | null, meld: Meld, etter: () => void = () => {}) {
  await lager.slettet(nokkel)
  etter()
  meld(`${navn({ tittel: tittel ?? '' })} er slettet.`)
}
