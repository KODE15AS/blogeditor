// Innlegget som er åpent: feltene rundt det, arbeidskopien og lagringen
// i WordPress. Teksten selv står i editoren (editor.ts).
//
// Arbeidskopien skrives hos Blogeditor mens brukeren arbeider, så
// ingenting går tapt om vinduet lukkes. «Lagre» sender innlegget til
// WordPress, som er fasit.
import type { Editor } from '@tiptap/core'
import { kall } from '../api'
import { tilDokument, ukjentTekst, type Dokument, type Tittelstil } from './adapter'
import { innholdet } from './editor'
import { lesMarkup, skrivMarkup } from './markup'
import { SPOR, sporFor } from './spor'
import { fraMarkupstil, tilMarkupstil } from './stil'
import { alle, type Blokk } from './tre'
import * as wp from './wp'

export type Fremhevet = { id: number; url: string; alt: string }

/** Feltene rundt innlegget. */
export type Felter = {
  /** Navnet på arbeidskopien: «wp-12», eller «ny-…» før innlegget finnes i WordPress. */
  nokkel: string
  wpId: number | null
  /** «ny»: finnes ikke i WordPress ennå. */
  status: wp.Status | 'ny'
  utdrag: string
  kategorier: number[]
  fremhevet: Fremhevet | null
  slug: string
  lenke: string
  /** Når WordPress sist endret innlegget, da det ble hentet eller lagret. */
  endretWp: string
  /** Stilen som er overstyrt for dette innlegget (`--editor-*`). */
  stil: Record<string, string>
  /**
   * Innlegget er et forslag fra en agent som skribenten ikke har tatt
   * stilling til: publisere, beholde som utkast eller slette
   * (Forslagsstripe.svelte).
   */
  forslag?: Forslag | null
}

/** `emne` og `fra`: brevet forslaget kom av. `original`: tittelen på innlegget det er en ny versjon av. */
export type Forslag = { emne?: string; fra?: string; original?: string }

type Arbeidskopi = Felter & { tittel: string; tittelstil?: Tittelstil; blokker: Blokk[]; ulagret: boolean; endret: number }
export type KopiIListe = { nokkel: string; tittel: string | null; wpId: number | null; status: string | null; ulagret: boolean; kategorier: number[]; endret: number }

/**
 * Innlegget er endret i WordPress etter at det ble åpnet her, for
 * eksempel i wp-admin. Å lagre nå ville skrive over den endringen.
 */
export class Konflikt extends Error {
  constructor(
    /** Når det ble endret (UTC, uten sone). */
    public endret: string,
    /** Hvem som lagret, når WordPress vet det. */
    public av: string,
  ) {
    const kl = new Date(`${endret}Z`).toLocaleString('nb-NO', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })
    super(`Innlegget er endret i WordPress ${av ? `av ${av} ` : ''}${kl}, etter at det ble åpnet her. Det er ikke lagret, så den endringen er ikke skrevet over.`)
  }
}

const SIST = 'blogeditor-sist-aapnet'

function nyNokkel(): string {
  return `ny-${Date.now().toString(36)}${Math.floor(Math.random() * 1296).toString(36)}`
}

function tomme(): Felter {
  return { nokkel: nyNokkel(), wpId: null, status: 'ny', utdrag: '', kategorier: [], fremhevet: null, slug: '', lenke: '', endretWp: '', stil: {} }
}

class Lager {
  felter = $state<Felter>(tomme())
  /** Dokumentet editoren starter med. Byttes når et annet innlegg åpnes. */
  dokument = $state.raw<Dokument>(tilDokument('', []))
  /** Teller opp for hvert innlegg som åpnes, så editoren lages på nytt med tom angrehistorikk. */
  aapnet = $state(0)
  /** Innlegget har endringer som ikke er lagret i WordPress. */
  ulagret = $state(false)
  lagrer = $state(false)
  /** Henter et innlegg. */
  henter = $state(false)
  /** Bilder som lastes opp nå. */
  lasterOpp = $state(0)
  meg = $state<wp.Meg | null>(null)
  kategoriliste = $state<wp.Kategori[]>([])
  /** Grunnen til at WordPress ikke svarer. Tom: den svarer. */
  wpFeil = $state('')
  /** Teller opp ved hver endring i editoren, for det som følger markøren. */
  puls = $state(0)
  /** Når en agent sist endret innlegget (millisekunder). */
  agent = $state(0)

  editor: Editor | null = null
  private timer: ReturnType<typeof setTimeout> | null = null

  /** Kobler til WordPress: hvem brukeren er der, og kategoriene. */
  async koble() {
    try {
      const [m, k] = await Promise.all([wp.meg(), wp.kategorier()])
      this.meg = m
      this.kategoriliste = k
      this.wpFeil = ''
    } catch (e) {
      this.wpFeil = (e as Error).message
    }
  }

  /** Åpner det som sto sist, ellers et nytt innlegg. */
  async start() {
    const sist = localStorage.getItem(SIST)
    if (sist) {
      try {
        this.vis(await kall<Arbeidskopi>('GET', `/api/arbeidskopier/${sist}`))
        return
      } catch {
        /* ingen arbeidskopi: innlegget er lagret i WordPress */
      }
      const id = /^wp-(\d+)$/.exec(sist)
      if (id) {
        const svar = await this.aapneWp(Number(id[1])).catch(() => null)
        if (svar && !svar.ukjent.length) return
      }
    }
    // En annen nettleser, eller en ny: det som sist ble skrevet og ikke er lagret i WordPress.
    const ulagret = (await this.kopier().catch(() => [])).find((k) => k.ulagret)
    if (ulagret) {
      try {
        this.vis(await kall<Arbeidskopi>('GET', `/api/arbeidskopier/${ulagret.nokkel}`))
        return
      } catch {
        /* et nytt innlegg i stedet */
      }
    }
    this.nytt()
  }

  /**
   * Viser et annet innlegg i editoren. Editoren lages på nytt (se
   * Redigering.svelte), og den gamle slippes her, så arbeidskopien for
   * det nye innlegget aldri skrives med teksten fra det gamle.
   */
  private bytt(felter: Felter, dokument: Dokument, ulagret: boolean) {
    if (this.timer) clearTimeout(this.timer)
    this.timer = null
    this.editor = null
    this.felter = felter
    this.dokument = dokument
    this.ulagret = ulagret
    this.aapnet += 1
    localStorage.setItem(SIST, felter.nokkel)
  }

  private vis(k: Arbeidskopi) {
    const { tittel, tittelstil, blokker, ulagret, endret: _endret, ...felter } = k
    this.bytt({ ...tomme(), ...felter }, tilDokument(tittel ?? '', blokker ?? [], tittelstil ?? {}), !!ulagret)
  }

  /** Et nytt, tomt innlegg. Det finnes ikke i WordPress før det lagres. */
  nytt() {
    this.skrivNaa()
    this.bytt(tomme(), tilDokument('', []), false)
  }

  /**
   * Et nytt innlegg med dette som utgangspunkt: tittelen, blokkene,
   * utdraget, det fremhevede bildet og stilen, med `kategorier`. Det
   * gamle innlegget røres ikke. Det nye lagres som arbeidskopi med en
   * gang, så det står i lista selv om ingen skriver i det.
   */
  async forgren(kategorier: number[]) {
    await this.skrivNaa()
    const { tittel, tittelstil, blokker } = this.innhold()
    const f = $state.snapshot(this.felter)
    const felter: Felter = { ...tomme(), utdrag: f.utdrag, kategorier, fremhevet: f.fremhevet, stil: f.stil }
    this.bytt(felter, tilDokument(tittel, blokker, tittelstil), true)
    const kopi: Arbeidskopi = { ...felter, tittel, tittelstil, blokker, ulagret: true, endret: Date.now() }
    await kall('PUT', `/api/arbeidskopier/${felter.nokkel}`, kopi).catch(() => null)
  }

  async aapneKopi(nokkel: string) {
    await this.skrivNaa()
    this.vis(await kall<Arbeidskopi>('GET', `/api/arbeidskopier/${nokkel}`))
  }

  /**
   * Åpner et innlegg fra WordPress. Svarer med det som hindrer
   * redigering, når noe gjør det: da åpnes ikke innlegget.
   */
  async aapneWp(id: number, forkastKopi = false): Promise<{ ukjent: string[]; kopi: boolean }> {
    await this.skrivNaa()
    this.henter = true
    try {
      const nokkel = `wp-${id}`
      const kopi = await kall<Arbeidskopi>('GET', `/api/arbeidskopier/${nokkel}`).catch(() => null)
      // Endringer som ikke er lagret i WordPress, går foran.
      if (!forkastKopi && kopi?.ulagret) {
        this.vis(kopi)
        return { ukjent: [], kopi: true }
      }
      const p = await wp.hentInnlegg(id)
      const lest = lesMarkup(p.markup)
      const ukjent = lest.blokker ? ukjentTekst(lest.blokker) : lest.ukjent
      const stil = lest.blokker ? fraMarkupstil(lest.stil) : null
      if (lest.blokker && !stil) ukjent.push('Innlegget har en stil Blogeditor ikke kjenner')
      if (!lest.blokker || !stil || ukjent.length) return { ukjent, kopi: false }
      const bilde = p.fremhevet ? await wp.hentMedia(p.fremhevet).catch(() => null) : null
      const felter: Felter = {
        ...tomme(),
        nokkel,
        wpId: p.id,
        status: p.status,
        utdrag: p.utdrag,
        kategorier: p.kategorier,
        fremhevet: bilde ? { id: bilde.id, url: (bilde.storrelser.large ?? bilde).url, alt: bilde.alt } : null,
        slug: p.slug,
        lenke: p.lenke,
        endretWp: p.endret,
        stil,
        // At innlegget er et forslag, vet bare arbeidskopien.
        forslag: p.status === 'draft' || p.status === 'pending' ? (kopi?.forslag ?? null) : null,
      }
      this.bytt(felter, tilDokument(p.tittel, lest.blokker, p.tittelstil), false)
      return { ukjent: [], kopi: false }
    } finally {
      this.henter = false
    }
  }

  /** Tittelen og treet slik de står i editoren nå. */
  innhold(): { tittel: string; tittelstil: Tittelstil; blokker: Blokk[] } {
    return this.editor ? innholdet(this.editor) : { tittel: '', tittelstil: {}, blokker: [] }
  }

  /** Noe er endret: innlegget er ulagret, og arbeidskopien skrives om litt. */
  merk() {
    this.ulagret = true
    if (this.timer) clearTimeout(this.timer)
    this.timer = setTimeout(() => this.skrivNaa(), 1200)
  }

  /** Setter et felt rundt innlegget. */
  sett(endring: Partial<Felter>) {
    this.felter = { ...this.felter, ...endring }
    this.merk()
  }

  /** Skriver arbeidskopien nå. */
  async skrivNaa() {
    if (this.timer) clearTimeout(this.timer)
    this.timer = null
    if (!this.editor) return
    const { tittel, tittelstil, blokker } = this.innhold()
    // Et nytt innlegg som ingen har skrevet i, er ikke verdt en arbeidskopi.
    if (this.felter.wpId === null && !this.ulagret) return
    const kopi: Arbeidskopi = { ...$state.snapshot(this.felter), tittel, tittelstil, blokker, ulagret: this.ulagret, endret: Date.now() }
    try {
      await kall('PUT', `/api/arbeidskopier/${kopi.nokkel}`, kopi)
    } catch {
      /* prøves igjen ved neste endring */
    }
  }

  /** Det som hindrer lagring i WordPress. Tom: innlegget kan lagres. */
  hindrer(): string {
    const { tittel, blokker } = this.innhold()
    if (this.lasterOpp > 0 || alle(blokker).some((b) => b.name === 'core/image' && b.attributes.url.startsWith('blob:'))) return 'Et bilde er ikke ferdig lastet opp. Vent litt, og prøv igjen.'
    if (!tittel && !blokker.length) return 'Innlegget er tomt.'
    if (!sporFor(this.felter.kategorier, this.kategoriliste)) return `Innlegget mangler spor. Velg «${SPOR[0].navn}» eller «${SPOR[1].navn}» under ··· → «Bilde, utdrag og spor».`
    return ''
  }

  /**
   * Lagrer innlegget i WordPress. Uten `status` beholder det statusen
   * det har: et utkast forblir utkast, et publisert innlegg oppdateres.
   */
  async lagre(status?: wp.Status, overskriv = false): Promise<void> {
    const hinder = this.hindrer()
    if (hinder) throw new Error(hinder)
    const { tittel, tittelstil, blokker } = this.innhold()
    this.lagrer = true
    try {
      const f = this.felter
      if (f.wpId !== null && f.endretWp && !overskriv) {
        const endret = await wp.endretI(f.wpId)
        if (endret && endret !== f.endretWp) throw new Konflikt(endret, await wp.sistLagretAv(f.wpId).catch(() => ''))
      }
      const p = await wp.lagreInnlegg(f.wpId, {
        tittel,
        tittelstil,
        markup: skrivMarkup(blokker, tilMarkupstil(f.stil)),
        utdrag: f.utdrag,
        kategorier: f.kategorier,
        fremhevet: f.fremhevet?.id ?? 0,
        slug: f.slug || undefined,
        status: status ?? (f.status === 'ny' ? 'draft' : f.status),
      })
      const gammel = f.nokkel
      // Et publisert innlegg er ikke lenger et forslag.
      const forslag = p.status === 'publish' || p.status === 'future' ? null : f.forslag
      this.felter = { ...f, nokkel: `wp-${p.id}`, wpId: p.id, status: p.status, slug: p.slug, lenke: p.lenke, endretWp: p.endret, kategorier: p.kategorier, forslag }
      this.ulagret = false
      localStorage.setItem(SIST, this.felter.nokkel)
      await this.skrivNaa()
      if (gammel !== this.felter.nokkel) await kall('DELETE', `/api/arbeidskopier/${gammel}`).catch(() => null)
    } finally {
      this.lagrer = false
    }
  }

  /**
   * Statusen er endret i WordPress utenom editoren (avpublisert fra
   * lista). Arbeidskopien får den nye statusen, så neste lagring ikke
   * publiserer innlegget igjen eller tar endringen for en konflikt.
   */
  async statusEndret(p: wp.WpInnlegg) {
    if (p.id === this.felter.wpId) {
      this.felter = { ...this.felter, status: p.status, endretWp: p.endret }
      await this.skrivNaa()
      return
    }
    const nokkel = `wp-${p.id}`
    const kopi = await kall<Arbeidskopi>('GET', `/api/arbeidskopier/${nokkel}`).catch(() => null)
    if (kopi) await kall('PUT', `/api/arbeidskopier/${nokkel}`, { ...kopi, status: p.status, endretWp: p.endret }).catch(() => null)
  }

  /** Forkaster arbeidskopien. Innlegget i WordPress røres ikke. */
  async forkast(nokkel: string) {
    await kall('DELETE', `/api/arbeidskopier/${nokkel}`)
    if (nokkel === this.felter.nokkel) {
      this.ulagret = false
      const forslag = this.felter.forslag
      if (this.felter.wpId !== null) {
        await this.aapneWp(this.felter.wpId, true)
        if (forslag && this.felter.status !== 'publish') this.felter = { ...this.felter, forslag }
      } else this.nytt()
    }
  }

  /**
   * Innlegget er flyttet til papirkurven, eller forkastet før det kom til
   * WordPress: arbeidskopien slettes, og editoren står med et nytt
   * innlegg. Editoren slippes først, så kopien ikke skrives på nytt.
   */
  async kastet() {
    const nokkel = this.felter.nokkel
    this.bytt(tomme(), tilDokument('', []), false)
    await kall('DELETE', `/api/arbeidskopier/${nokkel}`).catch(() => null)
  }

  /**
   * Et innlegg er slettet fra lista: `wp-12` er flyttet til papirkurven,
   * `ny-…` fantes bare her. Arbeidskopien slettes. Var det innlegget
   * som er åpent, står editoren med et nytt. Svarer med om det var det.
   */
  async slettet(nokkel: string): Promise<boolean> {
    if (nokkel === this.felter.nokkel) {
      await this.kastet()
      return true
    }
    await kall('DELETE', `/api/arbeidskopier/${nokkel}`).catch(() => null)
    return false
  }

  /** Editoren står med et nytt innlegg som ingen har skrevet i. */
  get tomt(): boolean {
    return this.felter.wpId === null && !this.ulagret
  }

  /** Merker innlegget som er åpent, som et forslag, eller tar merket bort. */
  async settForslag(forslag: Forslag | null) {
    if (!forslag && !this.felter.forslag) return
    this.felter = { ...this.felter, forslag }
    await this.skrivNaa()
  }

  async kopier(): Promise<KopiIListe[]> {
    return kall<KopiIListe[]>('GET', '/api/arbeidskopier')
  }
}

export const lager = new Lager()
