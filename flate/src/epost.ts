// Et brev til autoblog@kode15.no blir et oppdrag til Autoblog.
//
// Agentene kan ikke sette inn bilder: de når bare verktøyene i mcp.rs.
// Derfor gjør flaten det før Autoblog starter: et nytt innlegg i sporet,
// med bildene fra brevet lastet opp til WordPress som alle andre bilder
// (bilder.ts). Resten av vedleggene leser agentene med `les_vedlegg`.
import { tick } from 'svelte'
import { kall, type Brev, type Forberedt } from './api'
import { settInnBilder } from './innlegg/bilder'
import { lager } from './innlegg/lager.svelte'
import { nyttISpor, type Spor } from './innlegg/spor'
import { navnFra } from './tekst'

/**
 * Innlegget som sist ble gjort klart for et brev. Starter ikke Autoblog
 * (ingen kontakt med samtalen), står innlegget der med bildene, og neste
 * forsøk bruker det i stedet for å laste bildene opp en gang til.
 */
let klart: { uid: number; nokkel: string; bilder: number } | null = null

/** Editoren lages på nytt når et annet innlegg åpnes (Redigering.svelte). */
async function ventPaaEditoren() {
  await tick()
  for (let i = 0; i < 100 && !lager.editor; i += 1) await new Promise((r) => setTimeout(r, 50))
  if (!lager.editor) throw new Error('Editoren kom ikke opp med det nye innlegget. Prøv igjen.')
  return lager.editor
}

/**
 * Starter Autoblog med brevet: nytt innlegg i `spor`, bildene inn, og
 * oppdraget i en ny samtale. Svarer med det skribenten bør få vite i
 * tillegg. `steg` sier hva som skjer underveis.
 */
export async function startAutoblog(brev: Brev, spor: Spor, steg: (hva: string) => void): Promise<string[]> {
  const sagt: string[] = []
  if (klart?.uid !== brev.uid || klart.nokkel !== lager.felter.nokkel) {
    steg(brev.vedlegg.length ? 'Henter vedleggene …' : 'Lager innlegget …')
    const f = await kall<Forberedt>('POST', `/api/epost/${brev.uid}/forbered`)
    const bilder = f.filer.filter((x) => x.slag === 'bilde')
    const filer: File[] = []
    for (const b of bilder) {
      const svar = await fetch(`/api/innboks/${encodeURIComponent(b.id)}/${encodeURIComponent(b.fil)}`)
      if (!svar.ok) {
        sagt.push(`«${b.navn}» kom ikke fram fra Blogeditor.`)
        continue
      }
      const data = await svar.blob()
      filer.push(new File([data], b.navn, { type: data.type }))
    }
    // Det som sto åpent, tas vare på som arbeidskopi (lager.nytt).
    await nyttISpor(spor)
    // Stripen over innlegget sier hva det er, og lar skribenten velge
    // spor, publisere eller slette (Forslagsstripe.svelte).
    lager.felter = { ...lager.felter, forslag: { emne: brev.emne, fra: navnFra(brev.fra) } }
    const editor = await ventPaaEditoren()
    let inne = 0
    if (filer.length) {
      steg(filer.length === 1 ? 'Laster opp bildet …' : `Laster opp ${filer.length} bilder …`)
      const feil = await settInnBilder(editor, filer, null, false)
      inne = filer.length - feil.length
      sagt.push(...feil)
      await lager.skrivNaa()
    }
    klart = { uid: brev.uid, nokkel: lager.felter.nokkel, bilder: inne }
  }
  steg('Starter Autoblog …')
  await kall('POST', `/api/epost/${brev.uid}/start`, { bilder: klart.bilder })
  klart = null
  window.dispatchEvent(new Event('blogeditor-vis-samtale'))
  return sagt
}

/** Legger brevet bort uten å starte Autoblog. Det ligger i «Levert» i postboksen. */
export async function leggBort(brev: Brev) {
  await kall('DELETE', `/api/epost/${brev.uid}`, { bekreftet: true })
  if (klart?.uid === brev.uid) klart = null
}
