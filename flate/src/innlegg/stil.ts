// Stilen for ett innlegg. Standarden er temaet på kode15.no, og står i
// innhold.css. Det som er overstyrt for innlegget, er en liste med
// `--editor-*` og verdier.
//
// Overstyringen følger innlegget til den publiserte siden gjennom
// WordPress' egne stilattributter på blokkene (markup.ts, `Stil`):
// avsnittene og overskriftene i innlegget. Sitatene og bildetekstene
// følger temaet, i editoren som på nettsiden. Tittelen har sin egen
// justering og størrelse i panelet «Blokk» (adapter.ts, `Tittelstil`).
// Skriften kan ikke overstyres: nettsiden har bare skriftene temaet laster.
import type { Stil } from './markup'

export type Stilvalg = {
  /** Variabelen på roten av innlegget. */
  variabel: string
  navn: string
  /** Verdien i temaet, slik den vises når ingenting er overstyrt. */
  standard: string
} & ({ slag: 'tall'; min: number; maks: number; steg: number; enhet: 'px' | '' } | { slag: 'farge' } | { slag: 'valg'; valg: { navn: string; verdi: string }[] })

export const STILVALG: { gruppe: string; valg: Stilvalg[] }[] = [
  {
    gruppe: 'Brødtekst',
    valg: [
      { variabel: '--editor-storrelse', navn: 'Størrelse', standard: '16', slag: 'tall', min: 14, maks: 22, steg: 1, enhet: 'px' },
      { variabel: '--editor-linjehoyde', navn: 'Linjehøyde', standard: '1.7', slag: 'tall', min: 1.3, maks: 2, steg: 0.1, enhet: '' },
      { variabel: '--editor-farge-tekst', navn: 'Farge', standard: '#959593', slag: 'farge' },
    ],
  },
  {
    gruppe: 'Overskrifter',
    valg: [
      { variabel: '--editor-farge-overskrift', navn: 'Farge', standard: '#525d65', slag: 'farge' },
      {
        variabel: '--editor-vekt-overskrift',
        navn: 'Vekt',
        standard: '600',
        slag: 'valg',
        valg: [
          { navn: 'Lett (400)', verdi: '400' },
          { navn: 'Som temaet (600)', verdi: '600' },
          { navn: 'Fet (700)', verdi: '700' },
        ],
      },
    ],
  },
]

/** Fargene i KODE15s profil, som forslag der en farge velges. */
export const PROFILFARGER = [
  { navn: 'Skifer', verdi: '#233038' },
  { navn: 'Blågrå mørk', verdi: '#525d65' },
  { navn: 'Blågrå lys', verdi: '#77838c' },
  { navn: 'Nøytralgrå', verdi: '#959593' },
  { navn: 'Beige', verdi: '#bbad9a' },
]

const KJENTE = new Map(STILVALG.flatMap((g) => g.valg).map((v) => [v.variabel, v]))

/** Verdien slik den står i CSS, eller `null` når den ikke er gyldig for valget. */
function gyldig(v: Stilvalg, verdi: string): string | null {
  if (v.slag === 'tall') {
    const tall = Number(verdi)
    return Number.isFinite(tall) && tall >= v.min && tall <= v.maks ? `${tall}${v.enhet}` : null
  }
  if (v.slag === 'farge') return /^#[0-9a-f]{6}$/i.test(verdi) ? verdi.toLowerCase() : null
  return verdi && v.valg.some((x) => x.verdi === verdi) ? verdi : null
}

/** Overstyringene som gjelder: bare kjente variabler med gyldige verdier, og ikke de som er lik temaet. */
export function gjeldende(stil: Record<string, string> | undefined): Record<string, string> {
  const ut: Record<string, string> = {}
  for (const [variabel, verdi] of Object.entries(stil ?? {})) {
    const v = KJENTE.get(variabel)
    if (!v || verdi === v.standard) continue
    const css = gyldig(v, verdi)
    if (css !== null) ut[variabel] = css
  }
  return ut
}

/** `style` på roten av innlegget. */
export function stilattributt(stil: Record<string, string> | undefined): string {
  return Object.entries(gjeldende(stil))
    .map(([variabel, verdi]) => `${variabel}: ${verdi}`)
    .join('; ')
}

/** Hvor hver variabel står i stilen på blokkene. */
const PLASS: [string, 'tekst' | 'overskrift', string][] = [
  ['--editor-storrelse', 'tekst', 'fontSize'],
  ['--editor-linjehoyde', 'tekst', 'lineHeight'],
  ['--editor-farge-tekst', 'tekst', 'color'],
  ['--editor-farge-overskrift', 'overskrift', 'color'],
  ['--editor-vekt-overskrift', 'overskrift', 'fontWeight'],
]

/** Overstyringene slik de skrives på blokkene i WordPress. */
export function tilMarkupstil(stil: Record<string, string> | undefined): Stil {
  const g = gjeldende(stil)
  const ut: Record<string, Record<string, string>> = {}
  for (const [variabel, hvem, navn] of PLASS) if (g[variabel] !== undefined) (ut[hvem] ??= {})[navn] = g[variabel]
  return ut as Stil
}

/**
 * Overstyringene som står på blokkene i et innlegg fra WordPress.
 * `null`: stilen har noe Blogeditor ikke kan vise og skrive tilbake.
 */
export function fraMarkupstil(m: Stil): Record<string, string> | null {
  const kilde = m as Record<string, Record<string, string> | undefined>
  const ut: Record<string, string> = {}
  let ukjente = Object.values(kilde).reduce((sum, hvem) => sum + Object.keys(hvem ?? {}).length, 0)
  for (const [variabel, hvem, navn] of PLASS) {
    const verdi = kilde[hvem]?.[navn]
    if (verdi === undefined) continue
    const v = KJENTE.get(variabel)!
    const raa = v.slag === 'tall' && v.enhet && verdi.endsWith(v.enhet) ? verdi.slice(0, -v.enhet.length) : verdi
    if (gyldig(v, raa) !== (v.slag === 'farge' ? verdi.toLowerCase() : verdi)) return null
    ut[variabel] = v.slag === 'farge' ? raa.toLowerCase() : raa
    ukjente -= 1
  }
  return ukjente === 0 ? ut : null
}
