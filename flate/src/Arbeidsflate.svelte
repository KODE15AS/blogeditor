<script lang="ts">
  // Høyre rute: innlegget. Linjen øverst har det som brukes hele tiden:
  // innleggene, angre, modusen, lagre og publisere. Det som brukes
  // sjeldnere, ligger i menyen til høyre.
  import { onMount } from 'svelte'
  import Bekreft from './Bekreft.svelte'
  import Ikon from './Ikon.svelte'
  import Innleggsliste from './innlegg/Innleggsliste.svelte'
  import { lager } from './innlegg/lager.svelte'
  import Redigering from './innlegg/Redigering.svelte'
  import Stilpanel from './innlegg/Stilpanel.svelte'
  import { alle } from './innlegg/tre'
  import { startVerktoy } from './innlegg/verktoy'
  import { tilPapirkurven } from './innlegg/wp'

  let {
    visSamtale,
    byttSamtale,
    innstillinger,
    meld,
    wordpress,
  }: {
    visSamtale: boolean
    byttSamtale: () => void
    innstillinger: () => void
    meld: (melding: string, erFeil?: boolean) => void
    /** Navnet på nettstedet innleggene publiseres på. */
    wordpress: string
  } = $props()

  const MODUS = 'blogeditor-modus'
  const PANEL = 'blogeditor-blokkpanel-'
  let modus = $state<'tekst' | 'bilde'>(localStorage.getItem(MODUS) === 'bilde' ? 'bilde' : 'tekst')
  // Panelet «Blokk» står åpent i Bildemodus og lukket i Tekstmodus, til brukeren velger noe annet.
  let panel = $state({ tekst: localStorage.getItem(`${PANEL}tekst`) === 'ja', bilde: localStorage.getItem(`${PANEL}bilde`) !== 'nei' })
  let klar = $state(false)
  let aapen = $state<'' | 'liste' | 'publiser' | 'papirkurv' | 'forkast' | 'meny' | 'stil'>('')
  let arbeider = $state(false)

  onMount(() => {
    lager.koble()
    lager.start().finally(() => (klar = true))
    const stopp = startVerktoy()
    const skjult = () => document.visibilityState === 'hidden' && lager.skrivNaa()
    document.addEventListener('visibilitychange', skjult)
    return () => {
      stopp()
      document.removeEventListener('visibilitychange', skjult)
    }
  })

  function settModus(m: 'tekst' | 'bilde') {
    modus = m
    localStorage.setItem(MODUS, m)
    lager.puls += 1
    lager.editor?.commands.focus()
  }

  function byttPanel() {
    panel[modus] = !panel[modus]
    localStorage.setItem(`${PANEL}${modus}`, panel[modus] ? 'ja' : 'nei')
  }

  const kan = $derived.by(() => {
    lager.puls
    lager.aapnet
    const e = lager.editor
    return { angre: !!e?.can().undo(), gjorOm: !!e?.can().redo() }
  })

  const publisert = $derived(lager.felter.status === 'publish' || lager.felter.status === 'future' || lager.felter.status === 'private')
  const nettsted = $derived(wordpress || 'WordPress')

  const status = $derived.by(() => {
    if (lager.lasterOpp > 0) return 'Laster opp bilde …'
    if (lager.lagrer) return 'Lagrer …'
    const s = lager.felter.status
    if (s === 'ny') return lager.ulagret ? 'Ikke lagret i WordPress' : 'Nytt innlegg'
    const navn = s === 'publish' ? 'Publisert' : s === 'draft' ? 'Utkast' : s === 'future' ? 'Planlagt' : s === 'private' ? 'Privat' : 'Venter'
    return lager.ulagret ? `${navn} · endringer er ikke lagret` : `${navn} · lagret`
  })

  // «Agenten endret innlegget» står noen sekunder etter hver endring fra en agent.
  let agentNaa = $state(false)
  $effect(() => {
    if (!lager.agent) return
    agentNaa = true
    const timer = setTimeout(() => (agentNaa = false), 9000)
    return () => clearTimeout(timer)
  })

  async function lagre(somStatus?: 'draft' | 'publish') {
    if (lager.lagrer) return
    try {
      await lager.lagre(somStatus)
      if (somStatus === 'publish') meld(`Innlegget er publisert på ${nettsted}.`)
      else if (somStatus === 'draft' && publisert) meld('Innlegget er gjort om til utkast, og er ikke lenger synlig for leserne.')
    } catch (e) {
      meld((e as Error).message, true)
    }
  }

  // Det som bør være på plass før publisering. Bare tittelen er et krav.
  const sjekk = $derived.by(() => {
    if (aapen !== 'publiser') return null
    const { tittel, blokker } = lager.innhold()
    const bilder = alle(blokker).filter((b) => b.name === 'core/image')
    const utenAlt = bilder.filter((b) => b.name === 'core/image' && !b.attributes.alt).length
    return {
      hinder: !tittel ? 'Innlegget mangler tittel.' : lager.hindrer(),
      punkter: [
        { ok: !!lager.felter.utdrag.trim(), tekst: 'Utdrag', mangler: 'Uten utdrag bruker WordPress starten av teksten.' },
        { ok: lager.felter.kategorier.length > 0, tekst: 'Kategori', mangler: 'Uten kategori havner innlegget i standardkategorien.' },
        { ok: !!lager.felter.fremhevet, tekst: 'Fremhevet bilde', mangler: 'Innlegget vises uten bilde i lister.' },
        { ok: utenAlt === 0, tekst: 'Alt-tekst på bildene', mangler: `${utenAlt} ${utenAlt === 1 ? 'bilde mangler' : 'bilder mangler'} alt-tekst.` },
      ],
    }
  })

  async function publiser() {
    arbeider = true
    await lagre('publish')
    arbeider = false
    aapen = ''
  }

  async function kast() {
    arbeider = true
    try {
      const id = lager.felter.wpId
      if (id !== null) await tilPapirkurven(id)
      await lager.forkast(lager.felter.nokkel).catch(() => null)
      lager.nytt()
      meld('Innlegget ligger i papirkurven i WordPress.')
    } catch (e) {
      meld((e as Error).message, true)
    }
    arbeider = false
    aapen = ''
  }

  async function forkast() {
    arbeider = true
    try {
      await lager.forkast(lager.felter.nokkel)
    } catch (e) {
      meld((e as Error).message, true)
    }
    arbeider = false
    aapen = ''
  }

  function tast(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
      e.preventDefault()
      lagre()
    }
  }
</script>

<svelte:window onkeydown={tast} onclick={() => aapen === 'meny' && (aapen = '')} />

<div class="flate">
  <header class="topp">
    <button class="ikon" onclick={byttSamtale} title={visSamtale ? 'Skjul samtalen' : 'Vis samtalen'} aria-label="Vis eller skjul samtalen" data-test="bytt-samtale"><Ikon navn="panel" /></button>
    <img class="logo" src="/flate/kode15-app-logo.png" alt="KODE15.app" />
    <button class="knapp" onclick={() => (aapen = 'liste')} title="Åpne et annet innlegg, eller start et nytt" data-test="innlegg">Innlegg</button>
    <span class="status" class:ulagret={lager.ulagret} data-test="status">{status}</span>
    {#if agentNaa}
      <button class="agent" onclick={() => lager.editor?.commands.undo()} title="Angre det agenten gjorde (Ctrl+Z)" data-test="agent-endret">Agenten endret innlegget · Angre</button>
    {/if}
    <span class="luft"></span>
    <button class="ikon" disabled={!kan.angre} onclick={() => lager.editor?.chain().focus().undo().run()} title="Angre (Ctrl+Z)" aria-label="Angre" data-test="angre"><Ikon navn="angre" /></button>
    <button class="ikon" disabled={!kan.gjorOm} onclick={() => lager.editor?.chain().focus().redo().run()} title="Gjør om (Ctrl+Y)" aria-label="Gjør om" data-test="gjor-om"><Ikon navn="gjorom" /></button>
    <div class="modus" role="group" aria-label="Modus">
      <button class:valgt={modus === 'tekst'} aria-pressed={modus === 'tekst'} onclick={() => settModus('tekst')} title="Tekstmodus: skriv sammenhengende" data-test="tekstmodus">Tekst</button>
      <button class:valgt={modus === 'bilde'} aria-pressed={modus === 'bilde'} onclick={() => settModus('bilde')} title="Bildemodus: flytt blokkene og arbeid med bildene" data-test="bildemodus">Bilde</button>
    </div>
    <button class="ikon" class:aktiv={panel[modus]} onclick={byttPanel} title="Valgene for blokken markøren står i" aria-label="Vis eller skjul panelet Blokk" data-test="bytt-panel"><Ikon navn="stil" /></button>
    {#if publisert}
      <button class="knapp primar" disabled={!lager.ulagret || lager.lagrer || !!lager.wpFeil} onclick={() => lagre()} title="Lagrer endringene på {nettsted}. De er synlige med en gang. (Ctrl+S)" data-test="oppdater">Oppdater</button>
    {:else}
      <button class="knapp" disabled={(!lager.ulagret && lager.felter.status !== 'ny') || lager.lagrer || !!lager.wpFeil} onclick={() => lagre()} title="Lagrer i WordPress som utkast. Ikke synlig for leserne. (Ctrl+S)" data-test="lagre">Lagre utkast</button>
      <button class="knapp primar" disabled={lager.lagrer || !!lager.wpFeil || lager.meg?.kanPublisere === false} onclick={() => (aapen = 'publiser')} title={lager.meg?.kanPublisere === false ? 'Brukeren din i WordPress kan ikke publisere' : `Publiser innlegget på ${nettsted}`} data-test="publiser">Publiser</button>
    {/if}
    <div class="menyfeste">
      <button class="ikon" onclick={(e) => (e.stopPropagation(), (aapen = aapen === 'meny' ? '' : 'meny'))} title="Mer" aria-label="Mer" aria-expanded={aapen === 'meny'} data-test="mer"><Ikon navn="meny" tykk /></button>
      {#if aapen === 'meny'}
        <div class="meny" role="menu" data-test="meny">
          <button role="menuitem" onclick={() => (lager.nytt(), (aapen = ''))} data-test="meny-nytt">Nytt innlegg</button>
          <button role="menuitem" onclick={() => (aapen = 'stil')} data-test="meny-stil">Stil for innlegget</button>
          {#if lager.felter.lenke && lager.felter.status === 'publish'}
            <a role="menuitem" href={lager.felter.lenke} target="_blank" rel="noopener">Åpne på {nettsted}</a>
          {/if}
          {#if publisert}
            <button role="menuitem" onclick={() => lagre('draft')} data-test="meny-utkast">Gjør om til utkast</button>
          {/if}
          {#if lager.ulagret && lager.felter.wpId !== null}
            <button role="menuitem" onclick={() => (aapen = 'forkast')} data-test="meny-forkast">Forkast endringene</button>
          {/if}
          {#if lager.felter.wpId !== null || lager.ulagret}
            <button role="menuitem" class="fare" onclick={() => (aapen = 'papirkurv')} data-test="meny-papirkurv">{lager.felter.wpId !== null ? 'Flytt til papirkurven' : 'Forkast innlegget'}</button>
          {/if}
          <hr />
          <button role="menuitem" onclick={() => ((aapen = ''), innstillinger())} data-test="innstillinger">Agentene og modellene</button>
        </div>
      {/if}
    </div>
  </header>

  {#if lager.wpFeil}
    <div class="info" data-test="uten-wordpress">
      <span>Får ikke kontakt med WordPress: {lager.wpFeil} Du kan skrive, og arbeidet tas vare på her.</span>
      <button class="knapp" onclick={() => lager.koble()}>Prøv igjen</button>
    </div>
  {/if}

  <div class="under">
    {#if klar}
      {#key lager.aapnet}
        <Redigering {modus} panel={panel[modus]} {meld} />
      {/key}
    {:else}
      <p class="dempet venter">Henter innlegget …</p>
    {/if}
    {#if aapen === 'stil'}
      <Stilpanel lukk={() => (aapen = '')} />
    {/if}
  </div>
</div>

{#if aapen === 'liste'}
  <Innleggsliste lukk={() => (aapen = '')} {meld} />
{/if}

{#if aapen === 'publiser' && sjekk}
  <div class="slor" role="presentation" onclick={(e) => e.target === e.currentTarget && !arbeider && (aapen = '')}>
    <div class="dialog publiser" role="alertdialog" aria-modal="true" aria-labelledby="publiser-tittel" data-test="publiser-dialog">
      <h2 id="publiser-tittel">Publiser innlegget?</h2>
      <p>Innlegget blir synlig for alle på {nettsted}.</p>
      {#if sjekk.hinder}
        <p class="feil" data-test="publiser-hinder">{sjekk.hinder}</p>
      {/if}
      <ul>
        {#each sjekk.punkter as p}
          <li class:mangler={!p.ok}>
            <span class="tegn">{#if p.ok}<Ikon navn="hake" />{:else}–{/if}</span>
            <span><strong>{p.tekst}</strong>{#if !p.ok}<span class="dempet grunn">{p.mangler}</span>{/if}</span>
          </li>
        {/each}
      </ul>
      <div class="knapper">
        <button class="knapp" onclick={() => (aapen = '')} disabled={arbeider} data-test="publiser-avbryt">Avbryt</button>
        <button class="knapp primar" onclick={publiser} disabled={arbeider || !!sjekk.hinder} data-test="publiser-naa">{arbeider ? 'Publiserer …' : 'Publiser nå'}</button>
      </div>
    </div>
  </div>
{/if}

{#if aapen === 'papirkurv'}
  <Bekreft tittel={lager.felter.wpId !== null ? 'Flytte innlegget til papirkurven?' : 'Forkaste innlegget?'} ok={lager.felter.wpId !== null ? 'Flytt til papirkurven' : 'Forkast'} {arbeider} bekreft={kast} avbryt={() => (aapen = '')}>
    {#if lager.felter.wpId !== null}
      <p>Innlegget tas bort fra {nettsted}. Det ligger i papirkurven i WordPress, og kan hentes tilbake derfra.</p>
    {:else}
      <p class="advarsel">Innlegget er ikke lagret i WordPress, og kan ikke hentes tilbake.</p>
    {/if}
  </Bekreft>
{/if}

{#if aapen === 'forkast'}
  <Bekreft tittel="Forkaste endringene?" ok="Forkast" arbeiderTekst="Forkaster …" {arbeider} bekreft={forkast} avbryt={() => (aapen = '')}>
    <p>Innlegget blir slik det er lagret i WordPress. Det du har endret siden, går tapt.</p>
  </Bekreft>
{/if}

<style>
  .flate {
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  .topp {
    flex: none;
    height: var(--stripe);
    background: var(--k15-hvit);
    border-bottom: 1px solid var(--k15-linje);
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px 0 8px;
  }
  .logo {
    height: 26px;
    width: auto;
    display: block;
    margin-right: 6px;
  }
  .status {
    color: var(--k15-noytralgraa);
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }
  .status.ulagret {
    color: var(--k15-blaagraa-mork);
  }
  .agent {
    flex: none;
    border: 0.8px solid var(--k15-beige);
    border-radius: var(--k15-radius-knapp);
    background: var(--k15-bg);
    color: var(--k15-blaagraa-mork);
    font-size: 12px;
    padding: 2px 11px;
    cursor: pointer;
    white-space: nowrap;
  }
  .luft {
    flex: 1;
  }
  /* Tekst eller Bilde: to utseender på det samme innlegget. */
  .modus {
    flex: none;
    display: flex;
    border: 0.8px solid var(--k15-blaagraa-mork);
    border-radius: var(--k15-radius-knapp);
    overflow: hidden;
    margin: 0 4px;
  }
  .modus button {
    border: none;
    background: none;
    padding: 5px 14px;
    font-family: var(--k15-font-heading);
    font-size: 11px;
    letter-spacing: 0.4px;
    text-transform: uppercase;
    color: var(--k15-blaagraa-mork);
    cursor: pointer;
  }
  .modus button.valgt {
    background: var(--k15-blaagraa-mork);
    color: var(--k15-hvit);
  }
  .menyfeste {
    position: relative;
    flex: none;
  }
  .meny {
    position: absolute;
    right: 0;
    top: 36px;
    z-index: 15;
    min-width: 230px;
    background: var(--k15-hvit);
    border: 1px solid var(--k15-linje);
    border-radius: 10px;
    box-shadow: 0 10px 30px rgba(78, 71, 64, 0.16);
    padding: 6px;
    display: flex;
    flex-direction: column;
  }
  .meny button,
  .meny a {
    border: none;
    background: none;
    text-align: left;
    padding: 7px 10px;
    border-radius: 8px;
    cursor: pointer;
    color: var(--k15-skifer);
    text-decoration: none;
    font-size: 13px;
  }
  .meny button:hover,
  .meny a:hover {
    background: var(--k15-flate);
  }
  .meny .fare {
    color: var(--k15-signal-rod);
  }
  .meny hr {
    border: none;
    border-top: 1px solid var(--k15-linje);
    margin: 5px 0;
    width: 100%;
  }
  .info {
    flex: none;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 6px 14px;
    background: var(--k15-flate);
    border-bottom: 1px solid var(--k15-signal-gul);
    color: var(--k15-blaagraa-mork);
    font-size: 12px;
  }
  .info span {
    flex: 1;
  }
  .under {
    flex: 1;
    min-height: 0;
    position: relative;
  }
  .venter {
    padding: 48px;
  }
  .publiser {
    width: min(480px, 100%);
    align-self: center;
  }
  .publiser p {
    margin: 0 0 10px;
  }
  .publiser ul {
    list-style: none;
    margin: 14px 0 0;
    padding: 0;
  }
  .publiser li {
    display: flex;
    gap: 8px;
    align-items: flex-start;
    padding: 4px 0;
    color: var(--k15-signal-gronn);
  }
  .publiser li strong {
    font-weight: 500;
    color: var(--k15-skifer);
  }
  .publiser li.mangler {
    color: var(--k15-signal-gul);
  }
  .grunn {
    margin-left: 8px;
  }
  .tegn {
    flex: none;
    width: 20px;
    display: inline-flex;
    justify-content: center;
  }
</style>
