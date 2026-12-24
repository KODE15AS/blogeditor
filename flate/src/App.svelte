<script lang="ts">
  // Flaten er delt i to: samtalen med agenten til venstre, og innlegget
  // til høyre. Linjen over samtalen gjelder samtalen. Alt som gjelder
  // innlegget, står i høyre rute (Arbeidsflate).
  import { onMount } from 'svelte'
  import { Brudd, MAKS_OPPLAST, kall, storrelse, type Handling, type OpplastSvar, type Samtale, type Tilstand } from './api'
  import Arbeidsflate from './Arbeidsflate.svelte'
  import Epoststripe from './Epoststripe.svelte'
  import Innstillinger from './Innstillinger.svelte'
  import Samtalelinje from './Samtalelinje.svelte'
  import Samtaler from './Samtaler.svelte'

  let t = $state<Tilstand | null>(null)
  let feil = $state('')
  let beskjed = $state('')
  /** Det meldingen tilbyr, som «Angre». Følger meldingen. */
  let handling = $state<(Handling & { til: string }) | null>(null)
  /** Handlingen, så lenge meldingen den hører til, er den som står. */
  const tilbud = $derived(handling && handling.til === (feil || beskjed) ? handling : null)

  /** Utfører handlingen. Meldingen lukkes, og tilbudet med den, så det hentes først. */
  function taTilbudet() {
    const h = tilbud
    feil = ''
    beskjed = ''
    h?.utfor()
  }

  function meld(m: string, erFeil = false, h: Handling | null = null) {
    if (erFeil) feil = m
    else beskjed = m
    handling = h ? { ...h, til: m } : null
  }
  // Det den faste avlesningen av tilstanden melder. Går bort av seg selv
  // når tjeneren svarer igjen, for eksempel etter en omstart.
  let kontakt = $state('')
  let utenSvar = 0
  let ide = $state('')
  let ramme = $state<HTMLIFrameElement | null>(null)
  let aapen = $state<'' | 'innstillinger' | 'samtaler'>('')
  let lasterOpp = $state(false)
  // En annen skrev da vinduet ble åpnet, eller har tatt over. Blir
  // Blogeditor ledig, lastes siden på nytt, så alt starter rent.
  let varOpptatt = false
  let tarOver = $state(false)

  // --- Kolonnene ---
  // Samtalen til venstre, innlegget til høyre. Skillet kan dras, og
  // bredden huskes i nettleseren. Dobbeltklikk setter den tilbake.
  const KOLONNE = 'blogeditor-samtalebredde'
  const SKJULT = 'blogeditor-skjul-samtale'
  const STANDARD = 0.3
  let samtalebredde = $state(Number(localStorage.getItem(KOLONNE)) || STANDARD)
  let visSamtale = $state(localStorage.getItem(SKJULT) !== 'ja')
  let flate = $state<HTMLElement | null>(null)
  let drar = $state(false)

  function startDra(e: PointerEvent & { currentTarget: HTMLElement }) {
    e.preventDefault()
    if (!flate) return
    const el = e.currentTarget
    const bredde = flate.getBoundingClientRect().width
    const startX = e.clientX
    const start = samtalebredde
    // Skillet beholder pekeren også over rammen.
    try {
      el.setPointerCapture(e.pointerId)
    } catch {}
    drar = true
    const flytt = (ev: PointerEvent) => {
      samtalebredde = Math.max(0.18, Math.min(start + (ev.clientX - startX) / bredde, 0.6))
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
    samtalebredde = STANDARD
    localStorage.removeItem(KOLONNE)
  }

  function byttSamtale() {
    visSamtale = !visSamtale
    localStorage.setItem(SKJULT, visSamtale ? 'nei' : 'ja')
  }

  // Brevene til Autoblog står i stripen over samtalen. Er samtalen
  // skjult når det kommer et nytt, sies det fra.
  let brevFor = -1
  $effect(() => {
    const antall = t?.epost.length
    if (antall === undefined) return
    if (brevFor >= 0 && antall > brevFor && !visSamtale) beskjed = 'Autoblog har fått e-post. Vis samtalen for å lese brevet.'
    brevFor = antall
  })

  // Editoren ga en agent et oppdrag (Sporbytte.svelte): samtalen vises.
  onMount(() => {
    const vis = () => !visSamtale && byttSamtale()
    window.addEventListener('blogeditor-vis-samtale', vis)
    return () => window.removeEventListener('blogeditor-vis-samtale', vis)
  })

  // --- Fokus ---
  // Samtalen (code-server og Zoo Code) tar fokus når den er ferdig
  // lastet, og når en agent er ferdig med et svar. Skribenten skriver i
  // innlegget, og tastetrykkene skal ikke havne i samtalen. Fokus gis
  // derfor tilbake når det ikke var skribenten som gikk til samtalen:
  // pekeren er ikke over samtalen, eller skribenten skrev nettopp et
  // annet sted. Tab inn i samtalen slipper gjennom.
  let overSamtalen = false
  let sisteTast = 0
  let sisteTab = 0
  let hadde: HTMLElement | null = null

  onMount(() => {
    const inn = (e: FocusEvent) => {
      if (e.target instanceof HTMLElement && e.target !== ramme) hadde = e.target
    }
    const tast = (e: KeyboardEvent) => {
      if (e.key === 'Tab') sisteTab = Date.now()
      else sisteTast = Date.now()
    }
    const ut = () =>
      setTimeout(() => {
        if (!ramme || document.activeElement !== ramme || !hadde?.isConnected) return
        const naa = Date.now()
        if (naa - sisteTab < 500) return
        if (overSamtalen && naa - sisteTast > 1000) return
        hadde.focus({ preventScroll: true })
      })
    document.addEventListener('focusin', inn)
    document.addEventListener('keydown', tast, true)
    window.addEventListener('blur', ut)
    return () => {
      document.removeEventListener('focusin', inn)
      document.removeEventListener('keydown', tast, true)
      window.removeEventListener('blur', ut)
    }
  })

  // En beskjed som ikke er en feil, går bort av seg selv. Den som kan
  // angres, står lenger.
  $effect(() => {
    if (!beskjed) return
    const timer = setTimeout(() => (beskjed = ''), tilbud ? 30_000 : 8_000)
    return () => clearTimeout(timer)
  })

  async function les() {
    try {
      const ny = await kall<Tilstand>('GET', '/api/tilstand')
      t = ny
      if (ny.skriver) {
        varOpptatt = true
        feil = ''
      } else if (varOpptatt) {
        location.reload()
      }
      if (ny.ide !== ide) ide = ny.ide
      utenSvar = 0
      kontakt = ''
    } catch (e) {
      // Ett svar som uteblir, vises ikke. Etter to sies det fra.
      utenSvar += 1
      if (!(e instanceof Brudd)) kontakt = (e as Error).message
      else if (utenSvar >= 2) kontakt = 'Får ikke kontakt med Blogeditor. Prøver igjen …'
    }
  }

  onMount(() => {
    les()
    const timer = setInterval(les, 2500)
    return () => clearInterval(timer)
  })

  async function taOver() {
    tarOver = true
    try {
      await kall('POST', '/api/ta-over')
      location.reload()
    } catch (e) {
      feil = (e as Error).message
      tarOver = false
    }
  }

  // Økten fra Kontakter varer like lenge som tilgangstokenet (1 time),
  // og det finnes ingen refresh-tokens. Før den går ut, hentes en ny i en
  // skjult ramme med prompt=none. Personen merker ingenting så lenge
  // økten i Kontakter lever. Lykkes det ikke, laster neste kall siden på
  // nytt (main.ts), og da viser Kontakter innloggingen.
  let fornyer = false
  $effect(() => {
    const igjen = t?.okt_igjen
    if (t?.innlogget !== 'kontakter' || igjen == null || igjen > 300 || fornyer) return
    fornyer = true
    const r = document.createElement('iframe')
    r.hidden = true
    r.src = '/oidc/logg-inn?stille=1'
    const ferdig = (e: MessageEvent) => {
      if (e.origin !== location.origin || typeof e.data?.blogeditorFornyet !== 'boolean') return
      window.removeEventListener('message', ferdig)
      r.remove()
      // Prøv igjen om ett minutt hvis det ikke gikk. Økten har igjen til da.
      setTimeout(() => (fornyer = false), e.data.blogeditorFornyet ? 0 : 60_000)
      les()
    }
    window.addEventListener('message', ferdig)
    document.body.append(r)
  })

  async function prov(arbeid: () => Promise<void>) {
    feil = ''
    try {
      await arbeid()
    } catch (e) {
      feil = (e as Error).message
    }
    await les()
  }

  function lastRammen() {
    if (ramme) ramme.src = ide
  }

  async function nySamtale() {
    if (t?.opptatt && !confirm('Agenten arbeider. Samtalen avbrytes og ligger i historikken. Vil du starte en ny?')) return
    await prov(async () => {
      const svar = await kall<{ stoppet: boolean }>('POST', '/api/stopp')
      if (!svar.stoppet) lastRammen()
    })
  }

  /**
   * «Last opp fil»: legger filene i innboksen, og setter henvisningen
   * til hver av dem inn i skrivefeltet. Ingenting sendes.
   */
  async function lastOpp(filer: File[]) {
    if (lasterOpp) return
    lasterOpp = true
    const sagt: string[] = []
    const feilet: string[] = []
    let inne = 0
    for (const fil of filer) {
      if (fil.size > MAKS_OPPLAST) {
        feilet.push(`«${fil.name}» er ${storrelse(fil.size)}. Blogeditor tar imot filer opp til ${storrelse(MAKS_OPPLAST)}.`)
        continue
      }
      try {
        const svar = await kall<OpplastSvar>('POST', `/api/opplast?navn=${encodeURIComponent(fil.name)}`, fil)
        inne += 1
        if (!svar.satt_inn) sagt.push(`«${fil.name}» er lastet opp, men kom ikke inn i skrivefeltet (${svar.grunn}).`)
        if (svar.fil.merknad) sagt.push(`«${fil.name}»: ${svar.fil.merknad}`)
      } catch (e) {
        // Tjeneren nevner fila selv. Faller forbindelsen, gjør den ikke det.
        const m = (e as Error).message
        feilet.push(m.includes(fil.name) ? m : `«${fil.name}»: ${m}`)
      }
    }
    lasterOpp = false
    feil = feilet.join(' ')
    const hva = inne === 1 ? 'Fila er lastet opp, og henvisningen står i skrivefeltet.' : `${inne} filer er lastet opp, og henvisningene står i skrivefeltet.`
    // En feil står til den lukkes. Da sies resten i samme melding.
    if (feil) feil = [feil, inne ? hva : '', ...sagt].filter(Boolean).join(' ')
    else beskjed = [hva, ...sagt].join(' ')
  }

  async function aapneSamtale(s: Samtale) {
    if (s.vises) {
      aapen = ''
      return
    }
    if (t?.opptatt && !confirm('Agenten arbeider. Samtalen avbrytes når du åpner en annen. Vil du åpne?')) return
    aapen = ''
    await prov(async () => {
      await kall('POST', `/api/samtaler/${encodeURIComponent(s.id)}/aapne`)
    })
  }

</script>

{#if kontakt}
  <div class="melding kontakt" role="status" data-test="kontakt">
    <span>{kontakt}</span>
  </div>
{/if}
{#if feil || beskjed}
  <div class="melding" class:feil={!!feil} data-test="melding">
    <span>{feil || beskjed}</span>
    {#if tilbud}
      <button class="knapp primar" onclick={taTilbudet} data-test="melding-handling">{tilbud.tekst}</button>
    {/if}
    <button class="knapp" onclick={() => ((feil = ''), (beskjed = ''))}>Lukk</button>
  </div>
{/if}

{#if t?.skriver}
  <div class="opptatt" data-test="opptatt">
    <div class="opptatt-kort">
      <h2>{t.skriver} skriver i Blogeditor nå</h2>
      <p>Én skriver om gangen. Tar du over, ser {t.skriver} at du skriver, og kan ta tilbake.</p>
      <button class="knapp primar" disabled={tarOver} onclick={taOver} data-test="ta-over">Ta over</button>
    </div>
  </div>
{:else}
<main bind:this={flate} class:drar>
  {#if visSamtale}
    <!-- Pekeren over samtalen: bare for fokusvakten over, ikke en handling. -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <section class="kol samtale" style="flex-grow: {samtalebredde}" onpointerenter={() => (overSamtalen = true)} onpointerleave={() => (overSamtalen = false)} data-test="samtalen">
      <Samtalelinje {t} {lasterOpp} ny={nySamtale} historikk={() => (aapen = aapen === 'samtaler' ? '' : 'samtaler')} {lastOpp} />
      <Epoststripe {t} {meld} />
      {#if t && !t.opper}
        <div class="info" data-test="uten-opper">Agentene svarer ikke ennå: nøkkelen til Opper er ikke levert fra Bitvordr. Editoren virker som vanlig.</div>
      {/if}
      {#if ide}
        <iframe bind:this={ramme} src={ide} title="Samtalen med agenten" allow="clipboard-read; clipboard-write"></iframe>
      {/if}
    </section>
    <div class="skille" role="separator" aria-orientation="vertical" title="Dra for å endre bredden. Dobbeltklikk setter den tilbake." onpointerdown={startDra} ondblclick={tilbakestillBredde}></div>
  {/if}
  <section class="kol" style="flex-grow: {visSamtale ? 1 - samtalebredde : 1}" data-test="arbeidsflaten">
    <Arbeidsflate {visSamtale} {byttSamtale} wordpress={t?.wordpress ?? ''} sandkasse={!!t?.sandkasse} kanPublisere={t?.kan_publisere ?? true} loggUt={t?.innlogget === 'kontakter' ? t.bruker || 'deg' : ''} innstillinger={() => (aapen = aapen === 'innstillinger' ? '' : 'innstillinger')} opptatt={!!t?.opptatt} {meld} />
  </section>
</main>
{/if}

{#if aapen === 'innstillinger'}
  <Innstillinger
    lukk={() => (aapen = '')}
    lagret={() => {
      aapen = ''
      beskjed = 'Innstillingene er lagret. De gjelder fra neste samtale.'
      lastRammen()
      les()
    }}
  />
{/if}

{#if aapen === 'samtaler'}
  <Samtaler lukk={() => (aapen = '')} aapne={aapneSamtale} />
{/if}

<style>
  :global(#app) {
    display: flex;
    flex-direction: column;
  }
  .opptatt {
    flex: 1;
    display: grid;
    place-items: center;
    background: var(--k15-flate);
  }
  .opptatt-kort {
    max-width: 30rem;
    padding: 28px 32px;
    background: var(--k15-hvit);
    border: 1px solid var(--k15-linje);
    border-radius: 18px;
  }
  .opptatt-kort h2 {
    margin: 0 0 8px;
  }
  .info {
    flex: none;
    padding: 6px 12px;
    background: var(--k15-flate);
    border-bottom: 1px solid var(--k15-linje);
    color: var(--k15-blaagraa-mork);
    font-size: 12px;
  }
  .melding {
    position: fixed;
    top: 56px;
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
    width: 100%;
    border: none;
    display: block;
    background: var(--k15-hvit);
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
  /* Mens skillet dras, skal ikke rammen ta pekeren. */
  main.drar :global(iframe) {
    pointer-events: none;
  }
</style>
