<script lang="ts">
  // Høyre rute: innlegget. Linjen øverst har det som brukes hele tiden:
  // innleggene, angre, panelet «Blokk», lagre og publisere. Det som brukes
  // sjeldnere, ligger i menyen til høyre.
  import { onMount } from 'svelte'
  import type { Meld } from './api'
  import Bekreft from './Bekreft.svelte'
  import Ikon from './Ikon.svelte'
  import Innleggsliste from './innlegg/Innleggsliste.svelte'
  import { Konflikt, lager } from './innlegg/lager.svelte'
  import Forslagsstripe from './innlegg/Forslagsstripe.svelte'
  import Redigering from './innlegg/Redigering.svelte'
  import { advarsel, slettInnlegg, slettKopi } from './innlegg/sletting'
  import Sporbytte from './innlegg/Sporbytte.svelte'
  import Innleggspanel from './innlegg/Innleggspanel.svelte'
  import { medSpor, nyttISpor, SPOR, sporFor, type Spor } from './innlegg/spor'
  import Stilpanel from './innlegg/Stilpanel.svelte'
  import { alle } from './innlegg/tre'
  import { startVerktoy } from './innlegg/verktoy'

  let {
    visSamtale,
    byttSamtale,
    innstillinger,
    meld,
    wordpress,
    sandkasse,
    kanPublisere,
    opptatt,
    loggUt,
  }: {
    visSamtale: boolean
    byttSamtale: () => void
    innstillinger: () => void
    meld: Meld
    /** Navnet på nettstedet innleggene publiseres på. */
    wordpress: string
    /** Koblet til prøve-WordPress: ingenting her havner på kode15.no. */
    sandkasse: boolean
    /** Rettigheten fra Kontakter. Tjeneren spør på nytt før noe publiseres. */
    kanPublisere: boolean
    /** En agent arbeider i samtalen. */
    opptatt: boolean
    /** Navnet på den som er logget inn gjennom Kontakter. Tom: Tailscale, uten utlogging. */
    loggUt: string
  } = $props()
  const kanIkke = $derived(!kanPublisere ? 'Du har ikke rettigheten til å publisere. Be Jørn om rollen «Blogeditor».' : lager.meg?.kanPublisere === false ? 'Brukeren i WordPress kan ikke publisere' : '')

  const PANEL = 'blogeditor-blokkpanel'
  let panel = $state(localStorage.getItem(PANEL) === 'ja')
  let klar = $state(false)
  let aapen = $state<'' | 'liste' | 'publiser' | 'papirkurv' | 'forkast' | 'forgren' | 'meny' | 'stil' | 'innlegget'>('')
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

  function byttPanel() {
    panel = !panel
    localStorage.setItem(PANEL, panel ? 'ja' : 'nei')
  }

  const kan = $derived.by(() => {
    lager.puls
    lager.aapnet
    const e = lager.editor
    return { angre: !!e?.can().undo(), gjorOm: !!e?.can().redo() }
  })

  const publisert = $derived(lager.felter.status === 'publish' || lager.felter.status === 'future' || lager.felter.status === 'private')
  const nettsted = $derived(wordpress || 'WordPress')

  const sporet = $derived(sporFor(lager.felter.kategorier, lager.kategoriliste))

  const status = $derived.by(() => {
    if (lager.lasterOpp > 0) return 'Laster opp bilde …'
    if (lager.lagrer) return 'Lagrer …'
    const s = lager.felter.status
    const i = sporet ? ` i ${sporet.navn}` : ' uten spor'
    if (s === 'ny') return lager.ulagret ? `Nytt innlegg${i} · ikke lagret i WordPress` : `Nytt innlegg${i}`
    const navn = s === 'publish' ? 'Publisert' : s === 'draft' ? 'Utkast' : s === 'future' ? 'Planlagt' : s === 'private' ? 'Privat' : 'Venter'
    return lager.ulagret ? `${navn}${i} · endringer er ikke lagret` : `${navn}${i} · lagret`
  })

  // «Agenten endret innlegget» står noen sekunder etter hver endring fra en agent.
  let agentNaa = $state(false)
  $effect(() => {
    if (!lager.agent) return
    agentNaa = true
    const timer = setTimeout(() => (agentNaa = false), 9000)
    return () => clearTimeout(timer)
  })

  /** Lagringen som stoppet fordi innlegget er endret i WordPress. */
  let konflikt = $state<{ feil: Konflikt; somStatus?: 'draft' | 'publish' } | null>(null)

  async function lagre(somStatus?: 'draft' | 'publish', overskriv = false) {
    if (lager.lagrer) return
    try {
      await lager.lagre(somStatus, overskriv)
      if (somStatus === 'publish') meld(`Innlegget er publisert på ${nettsted}.`)
      else if (somStatus === 'draft' && publisert) meld('Innlegget er gjort om til utkast, og er ikke lenger synlig for leserne.')
    } catch (e) {
      if (e instanceof Konflikt) konflikt = { feil: e, somStatus }
      else meld((e as Error).message, true)
    }
  }

  async function lagreOver() {
    const k = konflikt
    konflikt = null
    if (k) await lagre(k.somStatus, true)
  }

  async function hentFraWordPress() {
    konflikt = null
    const id = lager.felter.wpId
    if (id === null) return
    try {
      await lager.aapneWp(id, true)
      meld('Innlegget står slik det er i WordPress nå.')
    } catch (e) {
      meld((e as Error).message, true)
    }
  }

  // Det som bør være på plass før publisering. Bare tittelen og sporet er krav.
  const sjekk = $derived.by(() => {
    if (aapen !== 'publiser') return null
    const { tittel, blokker } = lager.innhold()
    const bilder = alle(blokker).filter((b) => b.name === 'core/image')
    const utenAlt = bilder.filter((b) => b.name === 'core/image' && !b.attributes.alt).length
    return {
      hinder: !tittel ? 'Innlegget mangler tittel.' : lager.hindrer(),
      punkter: [
        { ok: !!lager.felter.utdrag.trim(), tekst: 'Utdrag', mangler: 'Uten utdrag bruker WordPress starten av teksten.', iPanelet: true },
        { ok: !!lager.felter.fremhevet, tekst: 'Fremhevet bilde', mangler: 'Innlegget vises uten bilde i lister.', iPanelet: true },
        { ok: utenAlt === 0, tekst: 'Alt-tekst på bildene', mangler: `${utenAlt} ${utenAlt === 1 ? 'bilde mangler' : 'bilder mangler'} alt-tekst.`, iPanelet: false },
      ],
    }
  })

  async function nytt(s: Spor) {
    aapen = ''
    try {
      await nyttISpor(s)
    } catch (e) {
      meld(`Fikk ikke lagt innlegget i «${s.navn}»: ${(e as Error).message}`, true)
    }
  }

  async function publiser() {
    arbeider = true
    await lagre('publish')
    arbeider = false
    aapen = ''
  }

  /** Sporet velges også der innlegget publiseres. Teksten skrives ikke om. */
  async function velgSpor(s: Spor) {
    if (sporet?.slug === s.slug) return
    try {
      lager.sett({ kategorier: await medSpor(lager.felter.kategorier, s) })
    } catch (e) {
      meld(`Fikk ikke lagt innlegget i «${s.navn}»: ${(e as Error).message}`, true)
    }
  }

  async function kast() {
    arbeider = true
    try {
      const { wpId: id, status, nokkel } = lager.felter
      const tittel = lager.innhold().tittel
      if (id !== null && status !== 'ny') await slettInnlegg({ id, status, tittel }, meld)
      else await slettKopi(nokkel, tittel, meld)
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
    <a class="logolenke" href="https://kode15.app/" title="Til kode15.app" data-test="logo"><img class="logo" src="/flate/kode15-app-logo.png" alt="KODE15.app" /></a>
    {#if sandkasse}
      <span class="sandkasse" title="Koblet til {nettsted}. Ingenting her havner på kode15.no." data-test="sandkasse">Sandkasse</span>
    {/if}
    <button class="knapp" onclick={() => (aapen = 'liste')} title="Åpne et annet innlegg, eller start et nytt" data-test="innlegg">Innlegg</button>
    <button class="status" class:ulagret={lager.ulagret} class:uten-spor={!sporet} onclick={() => (aapen = aapen === 'innlegget' ? '' : 'innlegget')} title="Bilde, utdrag og spor" data-test="status">{status}</button>
    {#if agentNaa}
      <button class="agent" onclick={() => lager.editor?.commands.undo()} title="Angre det agenten gjorde (Ctrl+Z)" data-test="agent-endret">Agenten endret innlegget · Angre</button>
    {/if}
    <span class="luft"></span>
    <button class="ikon" disabled={!kan.angre} onclick={() => lager.editor?.chain().focus().undo().run()} title="Angre (Ctrl+Z)" aria-label="Angre" data-test="angre"><Ikon navn="angre" /></button>
    <button class="ikon" disabled={!kan.gjorOm} onclick={() => lager.editor?.chain().focus().redo().run()} title="Gjør om (Ctrl+Y)" aria-label="Gjør om" data-test="gjor-om"><Ikon navn="gjorom" /></button>
    <button class="ikon" class:aktiv={panel} onclick={byttPanel} title="Valgene for blokken markøren står i" aria-label="Vis eller skjul panelet Blokk" data-test="bytt-panel"><Ikon navn="stil" /></button>
    {#if publisert}
      <button class="knapp primar" disabled={!lager.ulagret || lager.lagrer || !!lager.wpFeil || !!kanIkke} onclick={() => lagre()} title={kanIkke || `Lagrer endringene på ${nettsted}. De er synlige med en gang. (Ctrl+S)`} data-test="oppdater">Oppdater</button>
    {:else}
      <button class="knapp" disabled={(!lager.ulagret && lager.felter.status !== 'ny') || lager.lagrer || !!lager.wpFeil} onclick={() => lagre()} title="Lagrer i WordPress som utkast. Ikke synlig for leserne. (Ctrl+S)" data-test="lagre">Lagre utkast</button>
      <button class="knapp primar" disabled={lager.lagrer || !!lager.wpFeil || !!kanIkke} onclick={() => (aapen = 'publiser')} title={kanIkke || `Publiser innlegget på ${nettsted}`} data-test="publiser">Publiser</button>
    {/if}
    <div class="menyfeste">
      <button class="ikon" onclick={(e) => (e.stopPropagation(), (aapen = aapen === 'meny' ? '' : 'meny'))} title="Mer" aria-label="Mer" aria-expanded={aapen === 'meny'} data-test="mer"><Ikon navn="meny" tykk /></button>
      {#if aapen === 'meny'}
        <div class="meny" role="menu" data-test="meny">
          {#each SPOR as s (s.slug)}
            <button role="menuitem" onclick={() => nytt(s)} data-test="meny-nytt">{s.nytt}</button>
          {/each}
          {#if lager.felter.wpId !== null || lager.ulagret}
            <button role="menuitem" onclick={() => (aapen = 'forgren')} title="Et nytt innlegg med tittelen, teksten og bildene i dette. Dette røres ikke." data-test="meny-forgren">Nytt innlegg fra dette …</button>
          {/if}
          <hr />
          <button role="menuitem" onclick={() => (aapen = 'innlegget')} data-test="meny-innlegget">Bilde, utdrag og spor</button>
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
            <button role="menuitem" class="fare" onclick={() => (aapen = 'papirkurv')} data-test="meny-papirkurv">Slett innlegget …</button>
          {/if}
          <hr />
          <button role="menuitem" onclick={() => ((aapen = ''), innstillinger())} data-test="innstillinger">Agentene og modellene</button>
          {#if loggUt}
            <hr />
            <a role="menuitem" href="/oidc/logg-ut" title="Logget inn som {loggUt}" data-test="logg-ut">Logg ut</a>
          {/if}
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

  {#if klar && lager.felter.forslag && !publisert}
    <Forslagsstripe {opptatt} {kanIkke} publiser={() => (aapen = 'publiser')} slett={() => (aapen = 'papirkurv')} {meld} />
  {/if}

  <div class="under">
    {#if klar}
      {#key lager.aapnet}
        <Redigering {panel} {meld} />
      {/key}
    {:else}
      <p class="dempet venter">Henter innlegget …</p>
    {/if}
    {#if aapen === 'stil'}
      <Stilpanel lukk={() => (aapen = '')} />
    {:else if aapen === 'innlegget'}
      <Innleggspanel lukk={() => (aapen = '')} {meld} />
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
      <p>Innlegget blir synlig for alle på {nettsted}, under «Aktuelt».</p>
      <div class="hvor">
        <span>Sporet</span>
        <div class="segment" role="radiogroup" aria-label="Sporet innlegget publiseres i" data-test="publiser-spor">
          {#each SPOR as s (s.slug)}
            <button role="radio" aria-checked={sporet?.slug === s.slug} class:valgt={sporet?.slug === s.slug} onclick={() => velgSpor(s)} disabled={arbeider}>{s.navn}</button>
          {/each}
        </div>
      </div>
      {#if sjekk.hinder}
        <p class="feil" data-test="publiser-hinder">{sjekk.hinder}</p>
      {/if}
      <ul>
        {#each sjekk.punkter as p}
          <li class:mangler={!p.ok}>
            <span class="tegn">{#if p.ok}<Ikon navn="hake" />{:else}–{/if}</span>
            <span>
              <strong>{p.tekst}</strong>{#if !p.ok}<span class="dempet grunn">{p.mangler}</span>{/if}
              {#if !p.ok && p.iPanelet}<button class="lenkeknapp" onclick={() => (aapen = 'innlegget')} data-test="publiser-legg-til">Legg til</button>{/if}
            </span>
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
  <Bekreft tittel={lager.felter.forslag ? 'Slette forslaget?' : 'Slette innlegget?'} ok="Slett" {arbeider} bekreft={kast} avbryt={() => (aapen = '')}>
    {#each advarsel(lager.felter.wpId === null ? 'ny' : lager.felter.status, lager.ulagret) as linje}
      <p class:advarsel={lager.felter.wpId === null || lager.felter.status === 'publish'}>{linje}</p>
    {/each}
  </Bekreft>
{/if}

{#if konflikt}
  <div class="slor" role="presentation">
    <div class="dialog konflikt" role="alertdialog" aria-modal="true" aria-labelledby="konflikt-tittel" data-test="konflikt">
      <h2 id="konflikt-tittel">Endret i WordPress</h2>
      <p>{konflikt.feil.message}</p>
      <p class="dempet">Henter du versjonen fra WordPress, forsvinner det du har endret her. Lagrer du over, forsvinner endringen i WordPress. Den ligger likevel som en revisjon der.</p>
      <div class="knapper">
        <button class="knapp" onclick={() => (konflikt = null)} data-test="konflikt-avbryt">Avbryt</button>
        <button class="knapp" onclick={hentFraWordPress} data-test="konflikt-hent">Hent versjonen fra WordPress</button>
        <button class="knapp primar" onclick={lagreOver} data-test="konflikt-over">Lagre over</button>
      </div>
    </div>
  </div>
{/if}

{#if aapen === 'forgren'}
  <Sporbytte hva="forgren" {meld} lukk={() => (aapen = '')} />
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
  .logolenke {
    display: flex;
    flex: none;
  }
  .logo {
    height: 26px;
    width: auto;
    display: block;
    margin-right: 6px;
  }
  .sandkasse {
    flex: none;
    border-radius: var(--k15-radius-knapp);
    background: var(--k15-signal-gul);
    color: var(--k15-hvit);
    font-family: var(--k15-font-heading);
    font-size: 11px;
    letter-spacing: 1px;
    text-transform: uppercase;
    padding: 3px 10px;
  }
  .status {
    border: none;
    background: none;
    padding: 4px 6px;
    border-radius: 6px;
    cursor: pointer;
    color: var(--k15-noytralgraa);
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }
  .status:hover {
    background: var(--k15-flate);
  }
  .status.ulagret {
    color: var(--k15-blaagraa-mork);
  }
  .status.uten-spor {
    color: var(--k15-signal-gul);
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
  .publiser,
  .konflikt {
    width: min(480px, 100%);
    align-self: center;
  }
  .konflikt p {
    margin: 0 0 10px;
  }
  .publiser p {
    margin: 0 0 10px;
  }
  .hvor {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    margin: 12px 0 4px;
  }
  .hvor span {
    font-family: var(--k15-font-heading);
    font-size: 11px;
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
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
  .lenkeknapp {
    border: none;
    background: none;
    padding: 0 0 0 8px;
    font-size: 12px;
    color: var(--k15-blaagraa-mork);
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .tegn {
    flex: none;
    width: 20px;
    display: inline-flex;
    justify-content: center;
  }
</style>
