<script lang="ts">
  // Velgeren: Prosjektgruppen til venstre, Prosjektene i den til høyre.
  // En Prosjektgruppe er en konto hos GitHub (KODE15AS eller en av
  // orgene), og et Prosjekt er et repo i den.
  import { onMount, tick } from 'svelte'
  import { kall, type Gruppe, type Prosjekt, type Tilstand } from './api'

  let {
    t,
    arbeider,
    lukk,
    aapne,
    lukkProsjekt,
    lagNytt,
    slett,
  }: {
    t: Tilstand | null
    arbeider: boolean
    lukk: () => void
    aapne: (gruppe: string, p: Prosjekt) => void
    lukkProsjekt: () => void
    lagNytt: (gruppe: string, navn: string, beskrivelse: string) => Promise<boolean>
    slett: (gruppe: string, navn: string) => Promise<boolean>
  } = $props()

  // Gruppen velgeren sist sto på, huskes i nettleseren.
  const SIST = 'ravnkodr-prosjektgruppe'

  let grupper = $state<Gruppe[]>([])
  let lister = $state<Record<string, Prosjekt[]>>({})
  let feilet = $state<Record<string, string>>({})
  let valgt = $state('')
  let sok = $state('')
  let merket = $state(0)
  let feil = $state('')
  let visning = $state<'liste' | 'nytt'>('liste')
  let slettes = $state<Prosjekt | null>(null)
  let sletter = $state(false)
  // Det som bare finnes i arbeidskopien til Prosjektet som slettes.
  let usikret = $state<{ endret: number; upushet: number } | null>(null)
  let nyGruppe = $state('')
  let nyttNavn = $state('')
  let nyBeskrivelse = $state('')
  let sokefelt = $state<HTMLInputElement | null>(null)
  let avbrytKnapp = $state<HTMLButtonElement | null>(null)
  let listen = $state<HTMLElement | null>(null)

  async function lesGruppe(navn: string) {
    try {
      lister[navn] = await kall<Prosjekt[]>('GET', `/api/prosjekter?gruppe=${encodeURIComponent(navn)}`)
      delete feilet[navn]
    } catch (e) {
      feilet[navn] = (e as Error).message
    }
  }

  onMount(async () => {
    try {
      grupper = await kall<Gruppe[]>('GET', '/api/grupper')
    } catch (e) {
      feil = (e as Error).message
      return
    }
    const finnes = (n: string | null | undefined) => grupper.find((g) => g.navn.toLowerCase() === (n ?? '').toLowerCase())?.navn
    valgt = finnes(localStorage.getItem(SIST)) ?? finnes(t?.gruppe) ?? finnes(t?.sist_gruppe) ?? grupper[0]?.navn ?? ''
    sokefelt?.focus()
    // Alle gruppene leses med en gang: da viser hver gruppe hvor mange
    // Prosjekter den har, og et søk viser hvor treffene er.
    await Promise.all(grupper.map((g) => lesGruppe(g.navn)))
  })

  function velgGruppe(navn: string) {
    valgt = navn
    merket = 0
    localStorage.setItem(SIST, navn)
    lesGruppe(navn)
    sokefelt?.focus()
  }

  const ord = $derived(sok.toLowerCase().split(/\s+/).filter(Boolean))

  function passer(p: Prosjekt): boolean {
    const tekst = `${p.navn} ${p.beskrivelse}`.toLowerCase()
    return ord.every((o) => tekst.includes(o))
  }

  const treff = $derived((lister[valgt] ?? []).filter(passer))

  function antall(gruppe: string): string {
    const liste = lister[gruppe]
    if (!liste) return feilet[gruppe] ? '!' : '…'
    return String(ord.length ? liste.filter(passer).length : liste.length)
  }

  function erAapent(p: Prosjekt): boolean {
    return !!t?.aapent && t.gruppe?.toLowerCase() === valgt.toLowerCase() && t.repo?.toLowerCase() === p.navn.toLowerCase()
  }

  /** Hvor lenge siden det sist ble pushet til repoet. */
  function siden(iso: string): string {
    if (!iso) return 'tomt'
    const dager = Math.floor((Date.now() - new Date(iso).getTime()) / 86_400_000)
    if (dager <= 0) return 'i dag'
    if (dager === 1) return 'i går'
    if (dager < 14) return `${dager} dager siden`
    if (dager < 60) return `${Math.floor(dager / 7)} uker siden`
    if (dager < 730) return `${Math.floor(dager / 30)} md. siden`
    return `${Math.floor(dager / 365)} år siden`
  }

  function velg(p: Prosjekt) {
    if (erAapent(p)) lukk()
    else aapne(valgt, p)
  }

  async function flyttMerket(steg: number) {
    if (!treff.length) return
    merket = Math.max(0, Math.min(merket + steg, treff.length - 1))
    await tick()
    listen?.querySelector('.rad.merket')?.scrollIntoView({ block: 'nearest' })
  }

  function tast(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.preventDefault()
      if (slettes) slettes = null
      else if (visning === 'nytt') visning = 'liste'
      else lukk()
      return
    }
    if (slettes || visning !== 'liste') return
    if (e.key === 'ArrowDown') {
      e.preventDefault()
      flyttMerket(1)
    } else if (e.key === 'ArrowUp') {
      e.preventDefault()
      flyttMerket(-1)
    } else if (e.key === 'Enter' && document.activeElement === sokefelt && treff[merket]) {
      e.preventDefault()
      velg(treff[merket])
    }
  }

  async function sporSlett(p: Prosjekt) {
    slettes = p
    usikret = null
    await tick()
    // Avbryt har fokus, så Enter ikke sletter ved et uhell.
    avbrytKnapp?.focus()
    if (!p.mappe) return
    try {
      const svar = await kall<{ endret: number; upushet: number }>('GET', `/api/prosjekter/${encodeURIComponent(valgt)}/${encodeURIComponent(p.navn)}/usikret`)
      if (slettes === p) usikret = svar
    } catch {
      /* advarselen under gjelder uansett */
    }
  }

  async function bekreftSlett() {
    if (!slettes) return
    sletter = true
    const gruppe = valgt
    await slett(gruppe, slettes.navn)
    sletter = false
    slettes = null
    // Lista leses uansett: den viser hva som faktisk er slettet.
    await lesGruppe(gruppe)
  }

  function aapneNytt() {
    nyGruppe = valgt
    visning = 'nytt'
  }

  const gyldigNavn = $derived(/^[a-z0-9]+(-[a-z0-9]+)*$/.test(nyttNavn.trim()) && nyttNavn.trim().length >= 2)

  async function sendNytt() {
    await lagNytt(nyGruppe, nyttNavn.trim(), nyBeskrivelse)
  }
</script>

<svelte:window onkeydown={tast} />

<div class="slor" role="presentation" onclick={(e) => e.target === e.currentTarget && lukk()}>
  {#if visning === 'liste'}
    <div class="dialog velger" data-test="prosjektliste">
      <div class="hode">
        <h2>Åpne Prosjekt</h2>
        <span class="dempet">Å åpne starter og stopper ingenting som er i drift.</span>
        <span class="luft"></span>
        <button class="knapp" onclick={lukk}>Lukk</button>
      </div>
      {#if feil}<p class="feil">{feil}</p>{/if}

      <div class="to">
        <nav class="grupper" aria-label="Prosjektgruppe">
          <span class="kicker">Prosjektgruppe</span>
          {#each grupper as g}
            <button class="gruppe" class:valgt={g.navn === valgt} class:tom={ord.length > 0 && antall(g.navn) === '0'} onclick={() => velgGruppe(g.navn)} data-test={`gruppe-${g.navn}`}>
              <span class="gnavn">{g.navn}</span>
              <span class="tall" title={feilet[g.navn] ?? ''}>{antall(g.navn)}</span>
            </button>
          {/each}
          {#if grupper.length === 0 && !feil}<span class="dempet">Henter …</span>{/if}
        </nav>

        <div class="prosjekter">
          <span class="kicker">Prosjekt{valgt ? ` i ${valgt}` : ''}</span>
          <input
            class="felt"
            bind:this={sokefelt}
            bind:value={sok}
            oninput={() => (merket = 0)}
            placeholder="Søk på navn eller beskrivelse"
            autocomplete="off"
            spellcheck="false"
            data-test="sok"
          />
          <div class="liste" bind:this={listen}>
            {#if feilet[valgt]}
              <p class="feil">{feilet[valgt]}</p>
            {:else if !lister[valgt]}
              <p class="dempet tomt">Henter Prosjektene …</p>
            {:else if treff.length === 0}
              <p class="dempet tomt">{ord.length ? `Ingen Prosjekter i ${valgt} passer med «${sok.trim()}».` : `${valgt} har ingen Prosjekter ennå.`}</p>
            {/if}
            {#each treff as p, i (p.navn)}
              <div class="rad" class:merket={i === merket} class:aapent={erAapent(p)} onmouseenter={() => (merket = i)} role="presentation">
                <button class="om" onclick={() => velg(p)} disabled={arbeider} title={erAapent(p) ? 'Prosjektet er åpent' : p.mappe ? `Åpner ~/dev/${p.mappe}` : `Kloner til ~/dev/${p.navn} og åpner`} data-test={`aapne-${p.navn}`}>
                  <span class="tittel">
                    <strong>{p.navn}</strong>
                    {#if erAapent(p)}<span class="merke">åpent</span>{/if}
                    {#if p.kjorer}<span class="merke drift" title="Containere startet fra arbeidskopien kjører nå"><span class="prikk"></span>kjører</span>{/if}
                    {#if !p.mappe}<span class="merke lys" title="Repoet har ingen arbeidskopi i ~/dev. Det klones når du åpner det.">ikke klonet</span>{/if}
                  </span>
                  <span class="dempet beskrivelse">{p.beskrivelse || 'Uten beskrivelse'}</span>
                </button>
                <span class="dempet naar">{siden(p.endret)}</span>
                {#if erAapent(p)}
                  <button class="knapp" onclick={lukkProsjekt} disabled={arbeider}>Lukk</button>
                {:else}
                  <button class="knapp primar" onclick={() => velg(p)} disabled={arbeider}>{p.mappe ? 'Åpne' : 'Klon og åpne'}</button>
                {/if}
                <button class="knapp fare" onclick={() => sporSlett(p)} disabled={arbeider} title="Slett Prosjektet" data-test={`slett-${p.navn}`}>Slett</button>
              </div>
            {/each}
          </div>
        </div>
      </div>

      <div class="knapper">
        <span class="dempet hjelp">↑ ↓ flytter · Enter åpner · Esc lukker</span>
        <span class="luft"></span>
        <button class="knapp primar" onclick={aapneNytt} disabled={!valgt} data-test="nytt">Nytt Prosjekt{valgt ? ` i ${valgt}` : ''}</button>
      </div>
    </div>
  {:else}
    <form class="dialog" onsubmit={(e) => (e.preventDefault(), sendNytt())}>
      <h2>Nytt Prosjekt</h2>
      <p class="dempet">
        Ravnkodr lager repoet <strong>{nyGruppe}/{nyttNavn.trim() || '<navn>'}</strong> hos GitHub og arbeidskopien i ~/dev fra malen, og bygger og starter containeren, så
        startsiden står til høyre.
      </p>
      <h3>Prosjektgruppe</h3>
      <select class="felt" bind:value={nyGruppe} data-test="ny-gruppe">
        {#each grupper as g}
          <option value={g.navn}>{g.navn}</option>
        {/each}
      </select>
      <h3>Navn</h3>
      <!-- svelte-ignore a11y_autofocus -->
      <input class="felt" bind:value={nyttNavn} placeholder="mitt-prosjekt" autofocus autocomplete="off" spellcheck="false" data-test="nytt-navn" />
      <div class="dempet">Små bokstaver, tall og bindestrek. Samme navn brukes i GitHub, ~/dev, Docker og URL.</div>
      <h3>Beskrivelse</h3>
      <input class="felt" bind:value={nyBeskrivelse} placeholder="Én linje om hva Prosjektet er" autocomplete="off" data-test="ny-beskrivelse" />
      <div class="knapper">
        <button type="button" class="knapp" onclick={() => (visning = 'liste')}>Tilbake</button>
        <button type="submit" class="knapp primar" disabled={!gyldigNavn || !nyBeskrivelse.trim() || arbeider} data-test="lag">{arbeider ? 'Lager …' : 'Lag Prosjektet'}</button>
      </div>
    </form>
  {/if}
</div>

{#if slettes}
  <div class="slor over" role="presentation" onclick={(e) => e.target === e.currentTarget && !sletter && (slettes = null)}>
    <div class="dialog sporsmaal" role="alertdialog" aria-modal="true" aria-labelledby="slett-tittel" data-test="slett-dialog">
      <h2 id="slett-tittel">Er du sikker?</h2>
      <p>
        <strong>{valgt}/{slettes.navn}</strong> slettes for godt hos GitHub.
        {#if slettes.mappe}Arbeidskopien i ~/dev/{slettes.mappe} og samtalene slettes også for godt.{/if}
        Det finnes ingen papirkurv.
      </p>
      {#if usikret && (usikret.endret > 0 || usikret.upushet > 0)}
        <p class="advarsel" data-test="slett-usikret">
          Arbeidskopien har
          {[usikret.endret ? `${usikret.endret} ${usikret.endret === 1 ? 'fil' : 'filer'} som ikke er committet` : '', usikret.upushet ? `${usikret.upushet} ${usikret.upushet === 1 ? 'commit' : 'commits'} som ikke er pushet` : '']
            .filter(Boolean)
            .join(' og ')}. Det går tapt.
        </p>
      {/if}
      {#if slettes.kjorer}
        <p class="advarsel">Containerne til Prosjektet kjører nå. De stoppes og fjernes.</p>
      {/if}
      <div class="knapper">
        <button class="knapp" bind:this={avbrytKnapp} onclick={() => (slettes = null)} disabled={sletter} data-test="slett-avbryt">Avbryt</button>
        <button class="knapp fare fylt" onclick={bekreftSlett} disabled={sletter} data-test="slett-bekreftet">{sletter ? 'Sletter …' : 'OK'}</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .velger {
    width: min(1040px, 100%);
    display: flex;
    flex-direction: column;
    max-height: calc(100vh - var(--stripe) - 64px);
  }
  .hode {
    display: flex;
    align-items: baseline;
    gap: 14px;
    margin-bottom: 14px;
  }
  .hode h2 {
    margin: 0;
  }
  .luft {
    flex: 1;
  }
  .kicker {
    font-family: var(--k15-font-heading);
    font-size: 10px;
    letter-spacing: 1.8px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    display: block;
    margin-bottom: 8px;
  }
  .to {
    display: grid;
    grid-template-columns: 220px 1fr;
    gap: 20px;
    min-height: 0;
    flex: 1;
  }
  .grupper {
    display: flex;
    flex-direction: column;
    gap: 2px;
    border-right: 1px solid var(--k15-linje);
    padding-right: 16px;
    overflow: auto;
  }
  .gruppe {
    display: flex;
    align-items: center;
    gap: 8px;
    text-align: left;
    background: none;
    border: none;
    border-radius: 8px;
    padding: 7px 10px;
    cursor: pointer;
    color: var(--k15-skifer);
  }
  .gruppe:hover {
    background: var(--k15-flate);
  }
  .gruppe.valgt {
    background: var(--k15-blaagraa-mork);
    color: var(--k15-hvit);
  }
  .gruppe.tom:not(.valgt) {
    opacity: 0.45;
  }
  .gnavn {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }
  .tall {
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    color: var(--k15-noytralgraa);
  }
  .gruppe.valgt .tall {
    color: var(--k15-hvit);
    opacity: 0.8;
  }
  .prosjekter {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .liste {
    margin-top: 10px;
    overflow: auto;
    min-height: 240px;
    flex: 1;
  }
  .tomt {
    padding: 18px 4px;
  }
  .rad {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 4px 8px 4px 4px;
    border-radius: 8px;
    border: 1px solid transparent;
  }
  .rad + .rad {
    margin-top: 2px;
  }
  .rad.merket {
    background: var(--k15-flate);
    border-color: var(--k15-linje);
  }
  .rad.aapent {
    border-color: var(--k15-blaagraa-lys);
  }
  .om {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
    text-align: left;
    background: none;
    border: none;
    padding: 5px 6px;
    cursor: pointer;
    border-radius: 6px;
  }
  .om:disabled {
    cursor: wait;
  }
  .tittel {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .tittel strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .beskrivelse {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .naar {
    white-space: nowrap;
    font-size: 11px;
  }
  .merke {
    flex: none;
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 1px;
    background: var(--k15-blaagraa-mork);
    color: var(--k15-hvit);
    border: 1px solid var(--k15-blaagraa-mork);
    border-radius: 999px;
    padding: 0 8px;
    line-height: 1.6;
  }
  .merke.lys {
    background: var(--k15-flate);
    color: var(--k15-blaagraa-lys);
    border-color: var(--k15-linje);
  }
  .merke.drift {
    background: var(--k15-hvit);
    color: var(--k15-signal-gronn);
    border-color: var(--k15-signal-gronn);
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .prikk {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--k15-signal-gronn);
  }
  .rad .fare {
    opacity: 0;
  }
  .rad.merket .fare,
  .rad:focus-within .fare {
    opacity: 1;
  }
  .knapper {
    align-items: center;
  }
  .hjelp {
    font-size: 11px;
  }
  /* Spørsmålet ligger over velgeren. */
  .slor.over {
    z-index: 25;
    align-items: center;
  }
  .sporsmaal {
    width: min(440px, 100%);
  }
  .sporsmaal p {
    margin: 0 0 8px;
  }
  .advarsel {
    color: var(--k15-signal-rod);
  }
  .knapp.fylt {
    background: var(--k15-signal-rod);
    color: var(--k15-hvit);
    min-width: 84px;
  }
  .knapp.fylt:hover:not(:disabled) {
    background: var(--k15-signal-rod);
    filter: brightness(0.93);
  }
  @media (max-width: 760px) {
    .to {
      grid-template-columns: 1fr;
    }
    .grupper {
      flex-direction: row;
      flex-wrap: wrap;
      border-right: none;
      padding-right: 0;
    }
    .grupper .kicker {
      width: 100%;
    }
    .naar {
      display: none;
    }
  }
</style>
