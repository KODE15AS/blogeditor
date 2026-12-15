<script lang="ts">
  // Stripen øverst gjelder Prosjektet og websiden: Prosjektet,
  // containeren, filene og innstillingene. Under stripen er flaten delt
  // som i Cadifai og Studio: samtalen med Zoo Code til venstre (⅓), og
  // websiden til Prosjektet til høyre (⅔). Linjen over samtalen gjelder
  // samtalen: tittelen, agenten, ny samtale, historikken, «Last opp fil»,
  // Σ-inn og Σ-ut.
  import { onMount } from 'svelte'
  import { Brudd, MAKS_OPPLAST, kall, storrelse, type OpplastSvar, type Prosjekt, type Samtale, type SigmaSvar, type Tilstand } from './api'
  import Bekreft from './Bekreft.svelte'
  import Innstillinger from './Innstillinger.svelte'
  import Prosjektpanel from './Prosjektpanel.svelte'
  import Samtalelinje from './Samtalelinje.svelte'
  import Samtaler from './Samtaler.svelte'
  import Sigmaer from './Sigmaer.svelte'
  import Velger from './Velger.svelte'
  import Webside from './Webside.svelte'

  let t = $state<Tilstand | null>(null)
  let feil = $state('')
  let beskjed = $state('')
  // Fila beskjeden gjelder. Da har den «Vis», og står til den lukkes.
  let beskjedFil = $state('')
  // Det den faste avlesningen av tilstanden melder. Går bort av seg selv
  // når tjeneren svarer igjen, for eksempel etter en omstart.
  let kontakt = $state('')
  let utenSvar = 0
  // Det som tar tid, og som stripen venter på.
  let arbeider = $state('')
  let ide = $state('')
  let ramme = $state<HTMLIFrameElement | null>(null)
  let aapen = $state<'' | 'velger' | 'innstillinger' | 'prosjekt' | 'samtaler' | 'sigma'>('')
  let visning = $state<'samtale' | 'filer'>('samtale')
  // Σ-en som er merket når Σ-dialogen åpner.
  let sigmaValgt = $state('')
  let skriverSigma = $state(false)
  let lasterOpp = $state(false)
  // Σ-ut venter på «Er du sikker?»: samtalen slettes fra raven.
  let sigmaSpor = $state<{ s: Samtale; svar: (ok: boolean) => void } | null>(null)
  // Prosjektet varselet er skjult for.
  let skjultVarsel = $state('')

  // --- Kolonnene ---
  // Samtalen ⅓ til venstre, websiden ⅔ til høyre. Skillet kan dras, og
  // bredden huskes i nettleseren. Dobbeltklikk setter den tilbake.
  const KOLONNE = 'ravnkodr-samtalebredde'
  const WEB = 'ravnkodr-vis-web'
  let samtalebredde = $state(Number(localStorage.getItem(KOLONNE)) || 1 / 3)
  let visWeb = $state(localStorage.getItem(WEB) !== 'nei')
  let flate = $state<HTMLElement | null>(null)
  let drar = $state(false)
  // Filene står i samme rute som samtalen, og trenger mer plass enn
  // samtalen alene.
  const venstre = $derived(visning === 'samtale' ? samtalebredde : Math.max(samtalebredde, 0.55))

  function startDra(e: PointerEvent & { currentTarget: HTMLElement }) {
    e.preventDefault()
    if (!flate) return
    const el = e.currentTarget
    const bredde = flate.getBoundingClientRect().width
    const startX = e.clientX
    const start = venstre
    // Skillet beholder pekeren også over rammene.
    try {
      el.setPointerCapture(e.pointerId)
    } catch {}
    drar = true
    const flytt = (ev: PointerEvent) => {
      samtalebredde = Math.max(0.2, Math.min(start + (ev.clientX - startX) / bredde, 0.8))
    }
    const slipp = () => {
      el.removeEventListener('pointermove', flytt)
      el.removeEventListener('pointerup', slipp)
      el.removeEventListener('pointercancel', slipp)
      drar = false
      localStorage.setItem(KOLONNE, String(samtalebredde))
    }
    el.addEventListener('pointermove', flytt)
    el.addEventListener('pointerup', slipp)
    el.addEventListener('pointercancel', slipp)
  }

  function tilbakestillBredde() {
    samtalebredde = 1 / 3
    localStorage.removeItem(KOLONNE)
  }

  function byttWeb() {
    visWeb = !visWeb
    localStorage.setItem(WEB, visWeb ? 'ja' : 'nei')
  }

  const containertekst: Record<string, string> = {
    ingen: 'Ikke startet',
    bygger: 'Bygger …',
    kjorer: 'Kjører',
    stoppet: 'Stoppet',
    feilet: 'Feilet',
  }

  // En beskjed som ikke er en feil, går bort av seg selv. Den som har
  // «Vis», står til den lukkes eller til det kommer en ny.
  $effect(() => {
    if (!beskjed) {
      beskjedFil = ''
      return
    }
    if (beskjedFil) return
    const timer = setTimeout(() => (beskjed = ''), 12_000)
    return () => clearTimeout(timer)
  })

  async function les() {
    try {
      const ny = await kall<Tilstand>('GET', '/api/tilstand')
      t = ny
      // Rammen lastes bare når Prosjektet er et annet.
      if (ny.ide !== ide) {
        ide = ny.ide
        visning = 'samtale'
      }
      utenSvar = 0
      kontakt = ''
    } catch (e) {
      // Ett svar som uteblir, vises ikke. Etter to sies det fra.
      utenSvar += 1
      if (!(e instanceof Brudd)) kontakt = (e as Error).message
      else if (utenSvar >= 2) kontakt = 'Får ikke kontakt med Ravnkodr, for eksempel fordi Ravnkodr starter på nytt. Prøver igjen …'
    }
  }

  onMount(() => {
    les()
    const timer = setInterval(les, 2500)
    return () => clearInterval(timer)
  })

  /**
   * Kjører noe som tar tid, og viser feilen hvis det feiler. Faller
   * forbindelsen før svaret kommer, gjør tjeneren likevel arbeidet
   * ferdig. Da ventes det på at `lyktes` blir sant, før det meldes feil.
   */
  async function gjor(hva: string, arbeid: () => Promise<void>, lyktes?: () => boolean, etter?: () => void) {
    feil = ''
    beskjed = ''
    arbeider = hva
    try {
      try {
        await arbeid()
      } catch (e) {
        if (!(e instanceof Brudd) || !lyktes) throw e
        for (let i = 0; i < 30 && !lyktes(); i++) {
          await new Promise((r) => setTimeout(r, 2000))
          await les()
        }
        if (!lyktes()) throw e
        feil = ''
        etter?.()
      }
    } catch (e) {
      feil = (e as Error).message
    } finally {
      arbeider = ''
      await les()
    }
  }

  /** Svaret når en agent har bedt om å sette Prosjektet i drift. */
  async function byggSvar(ja: boolean) {
    try {
      await kall('POST', '/api/bygg', { ja })
    } catch (e) {
      feil = (e as Error).message
    }
    await les()
  }

  function lastRammen() {
    if (ramme) ramme.src = ide
    visning = 'samtale'
  }

  function aapneVelger() {
    aapen = aapen === 'velger' ? '' : 'velger'
  }

  function bekreftBytte(): boolean {
    return !t?.opptatt || confirm('En samtale går. Den avbrytes når du bytter Prosjekt, og står i historikken. Vil du bytte?')
  }

  /** Det som sies når Prosjektet som forlates, hadde en container startet herfra. */
  function omForlatt(): string {
    return t?.stoppes_ved_bytte && t.aapent ? `Containeren til ${t.aapent} er stoppet. Den startes igjen når du åpner Prosjektet.` : ''
  }

  const erAapent = (gruppe: string, repo: string) => t?.gruppe?.toLowerCase() === gruppe.toLowerCase() && t?.repo?.toLowerCase() === repo.toLowerCase()
  const sti = (gruppe: string, repo: string) => `/api/prosjekter/${encodeURIComponent(gruppe)}/${encodeURIComponent(repo)}`

  async function aapne(gruppe: string, p: Prosjekt) {
    if (!bekreftBytte()) return
    aapen = ''
    const forlatt = omForlatt()
    await gjor(
      p.mappe ? `Åpner ${p.navn} …` : `Kloner og åpner ${p.navn} …`,
      async () => {
        await kall('POST', `${sti(gruppe, p.navn)}/aapne`)
        beskjed = forlatt
      },
      () => erAapent(gruppe, p.navn),
      () => (beskjed = forlatt),
    )
  }

  async function lukk() {
    if (!bekreftBytte()) return
    aapen = ''
    const forlatt = omForlatt()
    await gjor(
      'Lukker Prosjektet …',
      async () => {
        await kall('POST', '/api/lukk')
        beskjed = forlatt
      },
      () => !t?.aapent,
      () => (beskjed = forlatt),
    )
  }

  async function lagNytt(gruppe: string, navn: string, beskrivelse: string): Promise<boolean> {
    if (!bekreftBytte()) return false
    const forlatt = omForlatt()
    let ok = false
    const ferdig = () => {
      aapen = ''
      beskjed = forlatt
      ok = true
    }
    await gjor(
      `Lager ${gruppe}/${navn} …`,
      async () => {
        await kall('POST', '/api/prosjekter', { gruppe, navn, beskrivelse })
        ferdig()
      },
      () => erAapent(gruppe, navn),
      ferdig,
    )
    return ok
  }

  async function slett(gruppe: string, navn: string): Promise<boolean> {
    let ok = false
    await gjor(`Sletter ${gruppe}/${navn} …`, async () => {
      try {
        await kall('DELETE', sti(gruppe, navn), { bekreftet: true })
      } catch (e) {
        // Forbindelsen falt. Tjeneren sletter ferdig, og lista viser når.
        if (!(e instanceof Brudd)) throw e
        let borte = false
        for (let i = 0; i < 30 && !borte; i++) {
          await new Promise((r) => setTimeout(r, 2000))
          try {
            const liste = await kall<Prosjekt[]>('GET', `/api/prosjekter?gruppe=${encodeURIComponent(gruppe)}`)
            borte = !liste.some((p) => p.navn.toLowerCase() === navn.toLowerCase())
          } catch {}
        }
        if (!borte) throw e
      }
      beskjed = `${gruppe}/${navn} er slettet.`
      ok = true
    })
    return ok
  }

  async function hent() {
    await gjor('Henter fra GitHub …', async () => {
      await kall('POST', '/api/hent')
      beskjed = 'Arbeidskopien er oppdatert fra GitHub.'
    })
  }

  async function nySamtale() {
    if (t?.opptatt && !confirm('En samtale går. Den avbrytes og står i historikken. Vil du starte en ny?')) return
    await gjor('', async () => {
      const svar = await kall<{ stoppet: boolean }>('POST', '/api/stopp')
      if (!svar.stoppet) lastRammen()
      visning = 'samtale'
    })
  }

  /**
   * Σ-ut: flytter samtalen i ruten, eller den som er oppgitt, fra raven
   * til Prosjektets repo. Spør først. Svaret er om samtalen ble flyttet.
   */
  function sigmaUt(samtale?: Samtale): Promise<boolean> {
    const s = samtale ?? t?.denne
    if (!s || sigmaSpor) return Promise.resolve(false)
    return new Promise((svar) => (sigmaSpor = { s, svar }))
  }

  async function bekreftSigma() {
    const spor = sigmaSpor
    if (!spor || skriverSigma) return
    const hvor = `${t?.gruppe}/${t?.repo}`
    let ok = false
    skriverSigma = true
    await gjor('Skriver Σ …', async () => {
      const svar = await kall<SigmaSvar>('POST', '/api/sigma/ut', { samtale: spor.s.id, bekreftet: true })
      // Uten sletting står samtalen på raven, og meldingen sier hvorfor.
      if (!svar.slettet) throw new Error(svar.melding)
      beskjed = `Σ-en ligger i ${svar.fil} i ${hvor} hos GitHub. Samtalen er slettet fra raven.`
      beskjedFil = svar.fil
      ok = true
    })
    skriverSigma = false
    sigmaSpor = null
    spor.svar(ok)
  }

  function avbrytSigma() {
    sigmaSpor?.svar(false)
    sigmaSpor = null
  }

  /** Σ-inn: setter en henvisning til fila i skrivefeltet. Den sendes ikke. */
  async function sigmaInn(sti: string): Promise<boolean> {
    let ok = false
    await gjor('', async () => {
      await kall('POST', '/api/sigma/inn', { sti })
      ok = true
    })
    return ok
  }

  /**
   * «Last opp fil»: legger filene i innboksen til Prosjektet, og setter
   * henvisningen til hver av dem inn i skrivefeltet. Ingenting sendes.
   */
  async function lastOpp(filer: File[]) {
    if (lasterOpp) return
    lasterOpp = true
    const sagt: string[] = []
    const feilet: string[] = []
    let inne = 0
    for (const [i, fil] of filer.entries()) {
      if (fil.size > MAKS_OPPLAST) {
        feilet.push(`«${fil.name}» er ${storrelse(fil.size)}. Ravnkodr tar imot filer opp til ${storrelse(MAKS_OPPLAST)}.`)
        continue
      }
      arbeider = filer.length > 1 ? `Laster opp ${i + 1} av ${filer.length}: ${fil.name} …` : `Laster opp ${fil.name} …`
      try {
        const svar = await kall<OpplastSvar>('POST', `/api/opplast?navn=${encodeURIComponent(fil.name)}`, fil)
        inne += 1
        if (!svar.satt_inn) sagt.push(`«${fil.name}» er lastet opp, men kom ikke inn i skrivefeltet (${svar.grunn}). Sett den inn fra «Opplastet» i panelet for Prosjektet.`)
        if (svar.fil.merknad) sagt.push(`«${fil.name}»: ${svar.fil.merknad}`)
      } catch (e) {
        // Tjeneren nevner fila selv. Faller forbindelsen, gjør den ikke det.
        const m = (e as Error).message
        feilet.push(m.includes(fil.name) ? m : `«${fil.name}»: ${m}`)
      }
    }
    arbeider = ''
    lasterOpp = false
    beskjedFil = ''
    feil = feilet.join(' ')
    const hva = inne === 1 ? 'Fila er lastet opp, og henvisningen står i skrivefeltet.' : `${inne} filer er lastet opp, og henvisningene står i skrivefeltet.`
    // En feil står til den lukkes. Da sies resten i samme melding.
    if (feil) feil = [feil, inne ? hva : '', ...sagt].filter(Boolean).join(' ')
    else beskjed = [hva, ...sagt].join(' ')
    visning = 'samtale'
  }

  /** Åpner Σ-inn med fila merket. Uten sti: den nyeste. */
  function visSigma(sti: string) {
    sigmaValgt = sti
    aapen = 'sigma'
  }

  function visBeskjedFil() {
    const sti = beskjedFil
    beskjed = ''
    visSigma(sti)
  }

  async function aapneSamtale(s: Samtale) {
    if (s.vises) {
      aapen = ''
      return
    }
    if (t?.opptatt && !confirm('En samtale går. Den avbrytes når du åpner en annen, og står i historikken. Vil du åpne?')) return
    aapen = ''
    await gjor('', async () => {
      await kall('POST', `/api/samtaler/${encodeURIComponent(s.id)}/aapne`)
    })
  }

  async function velgAgent(modus: string) {
    await gjor('', async () => {
      await kall('POST', '/api/agent', { modus })
    })
  }

  async function vis(hva: 'samtale' | 'filer') {
    const ny = visning === hva ? 'samtale' : hva
    await gjor('', async () => {
      await kall('POST', '/api/vis', { hva: ny })
      visning = ny
    })
  }
</script>

<header class="stripe">
  <img class="logo" src="/flate/kode15-app-logo.png" alt="KODE15.app" />
  <span class="navn">Ravnkodr</span>

  <button class="velger" onclick={aapneVelger} title="Velg Prosjekt" data-test="velger">
    <span class="kicker">Prosjekt</span>
    <span class="verdi">
      {#if t?.aapent}<span class="gruppe">{t.gruppe} /</span> {t.repo}{:else}Velg Prosjekt{/if}
    </span>
    <span class="pil">▾</span>
  </button>

  <span class="luft"></span>

  {#if arbeider}
    <span class="dempet">{arbeider}</span>
  {/if}

  {#if t?.aapent}
    <button class="knapp" class:aktiv={visning === 'filer'} onclick={() => vis('filer')} title="Vis filene i Prosjektet" data-test="filer">Filer</button>
    <button class="knapp container" onclick={() => (aapen = aapen === 'prosjekt' ? '' : 'prosjekt')} title={t.container.melding || 'Containeren og endringene i Prosjektet'} data-test="container">
      <span class="prikk {t.container.tilstand}"></span>
      {t.i_drift ? 'I drift' : (containertekst[t.container.tilstand] ?? t.container.tilstand)}
    </button>
  {/if}
  <button class="knapp" class:aktiv={visWeb} onclick={byttWeb} title="Vis eller skjul websiden til høyre for samtalen" data-test="webside">Webside</button>
  <button class="knapp" onclick={() => (aapen = aapen === 'innstillinger' ? '' : 'innstillinger')} title="Agentene og modellene" data-test="innstillinger">Innstillinger</button>
</header>

{#if kontakt}
  <div class="melding kontakt" role="status" data-test="kontakt">
    <span>{kontakt}</span>
  </div>
{/if}
{#if feil || beskjed}
  <div class="melding" class:feil={!!feil} data-test="melding">
    <span>{feil || beskjed}</span>
    {#if !feil && beskjedFil && t?.aapent}
      <button class="knapp primar" onclick={visBeskjedFil} title="Åpner Σ-inn med denne Σ-en merket" data-test="vis-sigma">Vis</button>
    {/if}
    <button class="knapp" onclick={() => ((feil = ''), (beskjed = ''))}>Lukk</button>
  </div>
{/if}

{#if t?.aapent && (t.bak ?? 0) > 0}
  <div class="info" data-test="bak">
    <span>GitHub har {t.bak} {t.bak === 1 ? 'commit' : 'commits'} som arbeidskopien i ~/dev/{t.aapent} mangler.</span>
    <button class="knapp" onclick={hent} disabled={!!arbeider} title="Kjører git pull --ff-only i arbeidskopien">Hent</button>
  </div>
{/if}
{#if t?.aapent && t.bygg_venter}
  <div class="info viktig" data-test="bygg-venter">
    <span>
      <strong>En agent ber om å sette {t.repo} i drift.</strong>
      Prosjektet er i drift, og den nye containeren erstatter den som kjører. Uten svar på ti minutter bygges ingenting.
    </span>
    <button class="knapp primar" onclick={() => byggSvar(true)} data-test="bygg-ja">Bygg og sett i drift</button>
    <button class="knapp" onclick={() => byggSvar(false)} data-test="bygg-nei">Nei</button>
  </div>
{/if}
{#if t?.aapent && t.varsel && skjultVarsel !== t.aapent}
  <div class="info" data-test="varsel">
    <span>{t.varsel}</span>
    <button class="knapp" onclick={() => (skjultVarsel = t?.aapent ?? '')}>Skjul</button>
  </div>
{/if}

<main bind:this={flate} class:drar>
  <section class="kol samtale" style="flex-grow: {visWeb ? venstre : 1}" data-test="samtalen">
    <Samtalelinje
      {t}
      {skriverSigma}
      {lasterOpp}
      ny={nySamtale}
      historikk={() => (aapen = aapen === 'samtaler' ? '' : 'samtaler')}
      {lastOpp}
      sigmaInn={() => visSigma('')}
      sigmaUt={() => sigmaUt()}
      {velgAgent}
    />
    {#if ide}
      <iframe bind:this={ramme} src={ide} title="Samtalen med Zoo Code" allow="clipboard-read; clipboard-write"></iframe>
    {/if}
  </section>
  {#if visWeb}
    <div class="skille" role="separator" aria-orientation="vertical" title="Dra for å endre bredden. Dobbeltklikk setter den tilbake." onpointerdown={startDra} ondblclick={tilbakestillBredde}></div>
    <section class="kol" style="flex-grow: {1 - venstre}" data-test="websiden">
      <Webside {t} velg={aapneVelger} />
    </section>
  {/if}
</main>

{#if aapen === 'velger'}
  <Velger {t} arbeider={!!arbeider} lukk={() => (aapen = '')} {aapne} lukkProsjekt={lukk} {lagNytt} {slett} />
{/if}

{#if aapen === 'innstillinger'}
  <Innstillinger
    lukk={() => (aapen = '')}
    lagret={() => {
      aapen = ''
      beskjedFil = ''
      beskjed = 'Innstillingene er lagret. De gjelder fra neste samtale.'
      lastRammen()
      les()
    }}
  />
{/if}

{#if aapen === 'prosjekt' && t?.aapent}
  <Prosjektpanel {t} lukk={() => (aapen = '')} />
{/if}

{#if aapen === 'samtaler'}
  <Samtaler {t} lukk={() => (aapen = '')} aapne={aapneSamtale} lagSigma={sigmaUt} {visSigma} />
{/if}

{#if aapen === 'sigma' && t?.aapent}
  <Sigmaer {t} forvalgt={sigmaValgt} lukk={() => (aapen = '')} settInn={sigmaInn} />
{/if}

{#if sigmaSpor}
  {@const s = sigmaSpor.s}
  <Bekreft arbeider={skriverSigma} arbeiderTekst={s.sigma?.fersk ? 'Sletter …' : 'Skriver Σ …'} bekreft={bekreftSigma} avbryt={avbrytSigma}>
    <div data-test="sigma-ut-sporsmaal">
      {#if s.sigma?.fersk}
        <p>Samtalen <strong>{s.tittel}</strong> er alt oppsummert i {s.sigma.sti}. Σ-en pushes til repoet {t?.gruppe}/{t?.repo} hos GitHub hvis den ikke er der.</p>
      {:else if s.sigma}
        <p>Samtalen <strong>{s.tittel}</strong> blir oppsummert på nytt, og Σ-en lagres i {s.sigma.sti} i repoet {t?.gruppe}/{t?.repo} hos GitHub.</p>
      {:else}
        <p>Samtalen <strong>{s.tittel}</strong> blir oppsummert, og Σ-en lagres i docs/sigma-historikk/ i repoet {t?.gruppe}/{t?.repo} hos GitHub.</p>
      {/if}
      <p class="advarsel">Når Σ-en er hos GitHub, slettes samtalen fra raven for godt. Den kan ikke åpnes eller fortsettes etterpå.</p>
      <p>Vil du videre, setter du Σ-en inn i en ny samtale med Σ-inn.</p>
    </div>
  </Bekreft>
{/if}

<style>
  /* Stripen øverst, så det som må sies, og flaten i resten av høyden. */
  :global(#app) {
    display: flex;
    flex-direction: column;
  }
  .stripe {
    flex: none;
    height: var(--stripe);
    background: var(--k15-hvit);
    border-bottom: 1px solid var(--k15-linje);
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 14px;
    position: relative;
    z-index: 30;
  }
  .logo {
    height: 28px;
    width: auto;
    display: block;
  }
  .navn {
    font-family: var(--k15-font-heading);
    color: var(--k15-blaagraa-mork);
    font-size: 15px;
    margin-right: 8px;
  }
  .kicker {
    font-family: var(--k15-font-heading);
    font-size: 9px;
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    display: block;
    line-height: 1.1;
  }
  .velger {
    display: grid;
    grid-template-columns: auto auto;
    column-gap: 6px;
    align-items: end;
    text-align: left;
    background: none;
    border: 1px solid var(--k15-linje);
    border-radius: 8px;
    padding: 3px 10px 4px;
    min-width: 0;
    cursor: pointer;
  }
  .velger:hover {
    background: var(--k15-flate);
  }
  .velger .kicker {
    grid-column: 1 / -1;
  }
  .verdi {
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 44ch;
    line-height: 1.3;
  }
  .verdi .gruppe {
    font-weight: 400;
    color: var(--k15-noytralgraa);
  }
  .info {
    flex: none;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 5px 14px;
    background: var(--k15-hvit);
    border-bottom: 1px solid var(--k15-linje);
    color: var(--k15-blaagraa-mork);
    font-size: 13px;
  }
  .info span {
    flex: 1;
    min-width: 0;
  }
  .info .knapp {
    padding: 3px 12px;
  }
  .info.viktig {
    padding: 9px 14px;
    background: var(--k15-flate);
    border-bottom: 2px solid var(--k15-blaagraa-mork);
  }
  .pil {
    color: var(--k15-noytralgraa);
    line-height: 1.3;
  }
  .luft {
    flex: 1;
  }
  .container {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .prikk {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--k15-noytralgraa);
    display: inline-block;
  }
  .prikk.kjorer {
    background: var(--k15-signal-gronn);
  }
  .prikk.bygger {
    background: var(--k15-signal-gul);
  }
  .prikk.feilet {
    background: var(--k15-signal-rod);
  }
  .melding {
    position: fixed;
    top: calc(var(--stripe) + 8px);
    left: 50%;
    transform: translateX(-50%);
    z-index: 40;
    background: var(--k15-hvit);
    border: 1px solid var(--k15-linje);
    border-radius: 14px;
    padding: 10px 14px;
    display: flex;
    gap: 14px;
    align-items: center;
    max-width: min(900px, 92vw);
    box-shadow: 0 10px 30px rgba(78, 71, 64, 0.12);
  }
  .melding.feil {
    border-color: var(--k15-signal-rod);
  }
  /* Nederst, så den ikke dekker en annen melding. */
  .melding.kontakt {
    top: auto;
    bottom: 16px;
    border-color: var(--k15-signal-gul);
  }
  main {
    flex: 1;
    min-height: 0;
    display: flex;
  }
  .kol {
    flex-basis: 0;
    min-width: 0;
    height: 100%;
    background: var(--k15-bg);
  }
  .kol.samtale {
    display: flex;
    flex-direction: column;
  }
  .kol.samtale iframe {
    flex: 1;
    min-height: 0;
    height: auto;
  }
  .skille {
    flex: none;
    width: 7px;
    cursor: col-resize;
    background: var(--k15-flate);
    border-left: 1px solid var(--k15-linje);
    border-right: 1px solid var(--k15-linje);
    touch-action: none;
  }
  .skille:hover,
  main.drar .skille {
    background: var(--k15-beige);
  }
  /* Mens skillet dras, skal ikke rammene ta pekeren. */
  main.drar :global(iframe) {
    pointer-events: none;
  }
  iframe {
    width: 100%;
    height: 100%;
    border: none;
    display: block;
    background: var(--k15-hvit);
  }
</style>
