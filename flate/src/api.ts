// Kallene til tjeneren i Ravnkodr.

export type Container = {
  /** ingen, bygger, kjorer, stoppet eller feilet */
  tilstand: string
  melding: string
  /** Prosjektet har en Compose-fil i roten, og kan startes herfra. */
  compose: boolean
  /** Hvor mange containere som kjører. */
  antall: number
}
export type Agent = {
  modus: string
  navn: string
  gjor: string
  trinn: string
  modell: string
  tenkenivaa: string
  /** Modusen i Zoo Code agenten svarer til, når den har en. */
  tilsvarer: string
  /** Det agenten kan gjøre, i klartekst. */
  verktoy: string[]
  rolle: string
}
/**
 * Σ-en til en samtale som fortsatt ligger på raven. `fersk`: samtalen
 * har ikke fortsatt etter at den ble skrevet, så bare slettingen gjenstår.
 */
export type SigmaKort = { sti: string; nr: number | null; fersk: boolean }
/** En samtale i Prosjektet, med deloppgavene regnet inn. */
export type Samtale = {
  id: string
  tittel: string
  oppdrag: string
  /** Millisekunder. */
  startet: number
  sist: number
  /** Dollar. */
  kostnad: number
  agenter: string[]
  deloppgaver: number
  sigma: SigmaKort | null
  /** Samtalen står i ruten nå. */
  vises: boolean
}
/**
 * En datert fil i Prosjektets repo som kan settes inn i en samtale: en Σ
 * (docs/sigma-historikk/), en plan (docs/planer-fremover/) eller en
 * overlevering (handover/).
 */
export type Sigma = {
  /** Stien i repoet. Den er navnet på fila overalt. */
  sti: string
  fil: string
  slag: 'sigma' | 'plan' | 'overlevering'
  /** ÅÅÅÅ-MM-DD */
  dato: string
  /** Nummeret på en Σ. */
  nr: number | null
  /** «N til N+1» for en overlevering. */
  fra: number | null
  til: number | null
  tittel: string
  /** Fila er ikke hos GitHub slik den står i arbeidskopien. */
  ulagret: boolean
  /** Σ-en handler om et emne, og er skrevet av en agent på forespørsel. */
  emne: boolean
  samtale: string | null
  bygger_paa: string[]
  /** Det samtalen kostet, i dollar, og agentene som var med. Samtalen selv er slettet. */
  kostnad: number | null
  agenter: string[]
}
/** Svaret på Σ-ut. Samtalen slettes bare når Σ-en er hos GitHub. */
export type SigmaSvar = { fil: string; pushet: boolean; slettet: boolean; melding: string }
export type Lenke = { hva: string; tilgang: string; url: string }
export type Tilstand = {
  /** Mappen i ~/dev til Prosjektet som er åpent. */
  aapent: string | null
  /** Prosjektgruppen og repoet hos GitHub. */
  gruppe: string | null
  repo: string | null
  sist_gruppe: string
  ide: string
  agent: string
  samtale: 'dirigent' | 'velg'
  agenter: Agent[]
  container: Container
  /** Prosjektet er Ravnkodr selv, og kan ikke bygges eller stoppes herfra. */
  selv: boolean
  /** Containeren kjørte da Prosjektet ble åpnet. Ravnkodr stopper den ikke. */
  i_drift: boolean
  /** Containeren er startet herfra, og stoppes når Prosjektet forlates. */
  stoppes_ved_bytte: boolean
  /** En agent venter på ja til å bygge og sette Prosjektet i drift. */
  bygg_venter: boolean
  /** Websiden til Prosjektet, når containeren er startet herfra. `start` endrer seg når den er startet på nytt. */
  web: { adresse: string; egen: string; start: string } | null
  /** Lenkene i README til Prosjektet. */
  lenker: Lenke[]
  /** Commitene hos GitHub som arbeidskopien mangler. */
  bak: number | null
  varsel: string
  opptatt: boolean
  /** Samtalen som står i ruten. `null` når ruten viser en tom samtale. */
  denne: Samtale | null
}
/** En Prosjektgruppe: en konto hos GitHub, enten KODE15AS eller en av orgene. */
export type Gruppe = { navn: string; bruker: boolean }
export type Prosjekt = {
  navn: string
  beskrivelse: string
  endret: string
  /** Mappen i ~/dev, når arbeidskopien finnes. */
  mappe: string | null
  /** Containere startet fra arbeidskopien kjører nå. */
  kjorer: boolean
}
export type Trinn = { modell: string; tenkenivaa: string }
export type Innstillinger = {
  samtale: 'dirigent' | 'velg'
  rekkefolge: 'fast' | 'dirigent'
  trinn: Record<string, Trinn>
  /** Lista modellen for hvert trinn velges fra: id-ene hos Opper. */
  modeller: string[]
  vakt: boolean
  tak_kall: number | null
  tak_kostnad: number | null
}
export type InnstillingerSvar = { innstillinger: Innstillinger; trinn: string[]; agenter: Agent[] }
export type Modell = {
  id: string
  navn: string
  kontekst: number
  tenkenivaaer: string[]
  /** Dollar per million tokens. */
  pris_inn: number
  pris_ut: number
  /** Et kall med flere tokens inn enn `over` koster `inn` og `ut` ganger så mye. */
  tillegg: { over: number; inn: number; ut: number } | null
  /** Den som har laget modellen, og den som kjører den. */
  produsent: string
  leverandor: string
  /** Produsenten kjører den selv, i vanlig utgave. */
  egen: boolean
  /** «priority», «flex» og lignende. Tom for den vanlige. */
  utgave: string
  utgitt: string
  tas_ut: string
  /** Ett navn for flere leverandører: Opper velger hvem som kjører. */
  samling: boolean
  fart: string
  kvalitet: string
  /** Grunnen når Opper ikke slipper modellen gjennom. */
  sperret: string | null
}

/**
 * En fil brukeren har lastet opp til samtalen. Den ligger hos Ravnkodr,
 * i data/innboks/, og ikke i Prosjektets repo.
 */
export type Opplastet = {
  /** Navnet på mappen fila ligger i. */
  id: string
  /** Navnet fila hadde hos brukeren. */
  navn: string
  /** Navnet originalen har i mappen. */
  fil: string
  slag: 'pdf' | 'dokument' | 'bilde' | 'tekst' | 'annet'
  /** Tekstutgaven i Markdown, når Ravnkodr har laget en. */
  tekst: string | null
  bytes: number
  /** ÅÅÅÅ-MM-DD TT:MM */
  tid: string
  /** Det brukeren bør vite om fila. Tom når alt gikk som ventet. */
  merknad: string
  /** Sidene i en PDF, og hvor mange av dem agenten leser som bilder. */
  sider: number | null
  sidebilder: number
  /** Fila agenten leser. */
  sti: string
}
export type OpplastSvar = { fil: Opplastet; satt_inn: boolean; grunn: string }
/** Den største fila Ravnkodr tar imot (`innboks::MAKS_BYTES`). */
export const MAKS_OPPLAST = 50 * 1024 * 1024

/** Forbindelsen falt før svaret kom. Tjeneren gjør likevel ferdig det den ble bedt om. */
export class Brudd extends Error {}

/** Et kall til tjeneren. Feiler det, kastes meldingen tjeneren ga. */
export async function kall<T>(metode: string, sti: string, kropp?: unknown): Promise<T> {
  // En fil sendes som den er. Alt annet er JSON.
  const fil = kropp instanceof Blob
  // Forbindelsen kan falle etter at tjeneren har tatt imot kallet.
  const brudd = () => new Brudd(metode === 'GET' ? 'Fikk ikke kontakt med Ravnkodr.' : 'Mistet kontakten med Ravnkodr før svaret kom. Det du ba om, kan likevel være gjort.')
  let svar: Response
  try {
    svar = await fetch(sti, {
      method: metode,
      headers: kropp === undefined ? {} : { 'Content-Type': fil ? 'application/octet-stream' : 'application/json' },
      body: kropp === undefined ? undefined : fil ? kropp : JSON.stringify(kropp),
    })
  } catch {
    throw brudd()
  }
  const tekst = await svar.text()
  let data: any = null
  try {
    data = tekst ? JSON.parse(tekst) : null
  } catch {
    /* ikke JSON */
  }
  if (!svar.ok) {
    // 502 til 504 uten melding fra tjeneren kommer fra det som står foran
    // den (Tailscale), mens containeren starter på nytt.
    if (!data?.feil && svar.status >= 502 && svar.status <= 504) throw brudd()
    throw new Error(data?.feil ?? (tekst.trim() || `Tjeneren svarte ${svar.status}`))
  }
  return data as T
}

/** «340 kB» eller «2,4 MB». */
export function storrelse(bytes: number): string {
  return bytes >= 1024 * 1024 ? `${(bytes / 1_048_576).toFixed(1).replace('.', ',')} MB` : `${Math.ceil(bytes / 1024)} kB`
}
