<script lang="ts">
  // Σ-inn: velg en Σ, en plan eller en overlevering i Prosjektet og sett
  // den inn i samtalen. To faner: «Σ Sigma historikk» er det som er
  // gjort (Σ-ene i docs/sigma-historikk/ og overleveringene i
  // handover/), og «Δ Plan fremover» er det som skal bygges
  // (docs/planer-fremover/). Til høyre står teksten i den som er merket.
  // Reglene står i docs/sigma-og-planer.md.
  import { onMount, tick } from 'svelte'
  import { kall, type Sigma, type Tilstand } from './api'
  import Bekreft from './Bekreft.svelte'
  import { dato, kostnad, markdown } from './tekst'

  let {
    t,
    forvalgt = '',
    lukk,
    settInn,
  }: {
    t: Tilstand | null
    /** Stien til fila som er merket når dialogen åpner. */
    forvalgt?: string
    lukk: () => void
    /** Setter fila inn i skrivefeltet. Svaret er om det gikk. */
    settInn: (sti: string) => Promise<boolean>
  } = $props()

  type Fane = 'sigma' | 'plan'
  const faneFor = (s: Sigma): Fane => (s.slag === 'plan' ? 'plan' : 'sigma')

  let sigmaer = $state<Sigma[] | null>(null)
  let sattInn = $state<string[]>([])
  /** Σ-ene der samtalen de er laget av, fortsatt ligger på raven. */
  let paaRaven = $state<string[]>([])
  let feil = $state('')
  let fane = $state<Fane>('sigma')
  // Det som er merket i hver fane, så det står der når en kommer tilbake.
  let merket = $state<Record<Fane, string>>({ sigma: '', plan: '' })
  let tekst = $state<Record<string, string>>({})
  let slettes = $state<Sigma | null>(null)
  let sletter = $state(false)
  let setter = $state(false)
  let lagrer = $state(false)
  let meny = $state(false)
  let listen = $state<HTMLElement | null>(null)

  // Søket leser hele teksten, og gjøres derfor av tjeneren.
  let soker = $state(false)
  let sok = $state('')
  let sokefelt = $state<HTMLInputElement | null>(null)
  /** Stien og linjen ordene står i. `null` når det ikke søkes. */
  let funnet = $state<Record<string, string> | null>(null)
  let leter = $state(false)

  const valgt = $derived(merket[fane])
  const iFanen = (f: Fane) => (sigmaer ?? []).filter((s) => faneFor(s) === f && (!funnet || s.sti in funnet))
  const treff = $derived(iFanen(fane))
  const antall = $derived({ sigma: iFanen('sigma').length, plan: iFanen('plan').length })
  const denne = $derived(treff.find((s) => s.sti === valgt) ?? null)

  async function les() {
    try {
      const svar = await kall<{ sigmaer: Sigma[]; satt_inn: string[]; paa_raven: string[] }>('GET', '/api/sigma')
      sigmaer = svar.sigmaer
      sattInn = svar.satt_inn
      paaRaven = svar.paa_raven
      feil = ''
    } catch (e) {
      feil = (e as Error).message
    }
  }

  onMount(async () => {
    await les()
    const forst = sigmaer?.find((s) => s.sti === forvalgt)
    if (forst) {
      fane = faneFor(forst)
      merket[fane] = forst.sti
    }
    await tick()
    listen?.querySelector('.rad.valgt')?.scrollIntoView({ block: 'nearest' })
  })

  // Er det som var merket, ikke i lista lenger, merkes den øverste.
  $effect(() => {
    if (!sigmaer) return
    if (!treff.some((s) => s.sti === valgt)) merket[fane] = treff[0]?.sti ?? ''
  })

  // Teksten hentes første gang fila merkes.
  $effect(() => {
    const sti = valgt
    if (!sti || tekst[sti] !== undefined) return
    kall<{ tekst: string }>('GET', `/api/sigma/fil?sti=${encodeURIComponent(sti)}`)
      .then((svar) => (tekst[sti] = svar.tekst))
      .catch((e) => (feil = (e as Error).message))
  })

  // Søket venter til det ikke skrives, og et svar som kommer for sent,
  // brukes ikke.
  $effect(() => {
    const q = sok.trim()
    if (!q) {
      funnet = null
      leter = false
      return
    }
    leter = true
    let gjelder = true
    const timer = setTimeout(async () => {
      try {
        const svar = await kall<{ treff: { sti: string; utdrag: string }[] }>('GET', `/api/sigma/sok?q=${encodeURIComponent(q)}`)
        if (gjelder) funnet = Object.fromEntries(svar.treff.map((x) => [x.sti, x.utdrag]))
      } catch (e) {
        if (gjelder) feil = (e as Error).message
      }
      if (gjelder) leter = false
    }, 180)
    return () => {
      gjelder = false
      clearTimeout(timer)
    }
  })

  async function aapneSok() {
    soker = true
    await tick()
    sokefelt?.focus()
    sokefelt?.select()
  }

  function lukkSok() {
    soker = false
    sok = ''
  }

  const nummer = (s: Sigma) =>
    s.slag === 'sigma' ? (s.nr !== null ? `Σ ${s.nr}` : '') : s.slag === 'overlevering' ? (s.fra !== null && s.til !== null ? `overlevering ${s.fra} til ${s.til}` : 'overlevering') : ''
  const hva = (s: Sigma) => (s.slag === 'plan' ? 'Planen' : s.slag === 'sigma' ? 'Σ-en' : 'Overleveringen')

  async function inn(sti: string) {
    if (setter) return
    setter = true
    const ok = await settInn(sti)
    setter = false
    if (ok) lukk()
  }

  async function lagre(s: Sigma) {
    lagrer = true
    try {
      await kall('POST', '/api/sigma/lagre', { sti: s.sti })
      feil = ''
    } catch (e) {
      feil = (e as Error).message
    }
    lagrer = false
    await les()
  }

  async function bekreftSlett() {
    if (!slettes) return
    sletter = true
    try {
      const svar = await kall<{ pushet: boolean; melding: string }>('DELETE', `/api/sigma/fil?sti=${encodeURIComponent(slettes.sti)}`, { bekreftet: true })
      feil = svar.pushet ? '' : svar.melding
    } catch (e) {
      feil = (e as Error).message
    }
    sletter = false
    slettes = null
    await les()
  }

  function be(om: 'slett' | 'lukk') {
    meny = false
    if (om === 'lukk') lukk()
    else if (denne && denne.slag !== 'overlevering') slettes = denne
  }

  async function flytt(steg: number) {
    if (!treff.length) return
    const i = Math.max(0, treff.findIndex((s) => s.sti === valgt))
    merket[fane] = treff[Math.max(0, Math.min(i + steg, treff.length - 1))].sti
    await tick()
    listen?.querySelector('.rad.valgt')?.scrollIntoView({ block: 'nearest' })
  }

  function tast(e: KeyboardEvent) {
    if (slettes) return
    const her = document.activeElement
    const iFelt = her === sokefelt
    if (e.key === 'Escape') {
      e.preventDefault()
      if (meny) meny = false
      else if (soker) lukkSok()
      else lukk()
    } else if (e.key === 'ArrowDown') {
      e.preventDefault()
      flytt(1)
    } else if (e.key === 'ArrowUp') {
      e.preventDefault()
      flytt(-1)
    } else if (!iFelt && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) {
      e.preventDefault()
      fane = e.key === 'ArrowLeft' ? 'sigma' : 'plan'
    } else if (!iFelt && (e.key === '/' || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f'))) {
      e.preventDefault()
      aapneSok()
    } else if (e.key === 'Enter' && denne && (iFelt || !(her instanceof HTMLButtonElement) || her.classList.contains('rad'))) {
      // På en knapp gjør Enter det knappen gjør.
      e.preventDefault()
      inn(denne.sti)
    }
  }
</script>

<svelte:window onkeydown={tast} />

<div class="slor" role="presentation" onclick={(e) => e.target === e.currentTarget && lukk()}>
  <div class="dialog sigmaer" data-test="sigma-dialog">
    <div class="hode">
      <h2>Σ-inn</h2>
      <div class="faner" role="tablist">
        <button type="button" role="tab" aria-selected={fane === 'sigma'} class:valgt={fane === 'sigma'} onclick={() => (fane = 'sigma')} title="Det som er gjort: Σ-ene i docs/sigma-historikk/ og overleveringene i handover/" data-test="fane-sigma">
          <span class="tegn">Σ</span> Sigma historikk <span class="antall">{sigmaer ? antall.sigma : ''}</span>
        </button>
        <button type="button" role="tab" aria-selected={fane === 'plan'} class:valgt={fane === 'plan'} onclick={() => (fane = 'plan')} title="Det som skal bygges: planene i docs/planer-fremover/" data-test="fane-plan">
          <span class="tegn plan">Δ</span> Plan fremover <span class="antall">{sigmaer ? antall.plan : ''}</span>
        </button>
      </div>
      <span class="luft"></span>
      <div class="knapper">
        {#if soker}
          <span class="sok">
            <input class="felt" bind:this={sokefelt} bind:value={sok} placeholder="Søk i tittel og tekst" autocomplete="off" spellcheck="false" aria-label="Søk i tittel og tekst" data-test="sigmasok" />
            <button type="button" class="tom" onclick={lukkSok} title="Lukk søket" aria-label="Lukk søket">×</button>
          </span>
        {:else}
          <button type="button" class="knapp ikon" onclick={aapneSok} title="Søk i tittel og i hele teksten (/)" aria-label="Søk" data-test="sok-ikon">
            <svg viewBox="0 0 20 20" aria-hidden="true">
              <circle cx="8.6" cy="8.6" r="5.1" />
              <path d="M12.4 12.4l4.4 4.4" />
            </svg>
          </button>
        {/if}
        <button
          class="knapp fare bred"
          onclick={() => be('slett')}
          disabled={!denne || denne.slag === 'overlevering'}
          title={denne?.slag === 'overlevering' ? 'Overleveringer i handover/ slettes ikke herfra' : denne ? `Slett ${hva(denne).toLowerCase()} fra Prosjektet` : ''}
          data-test="slett-sigma">Slett</button>
        <button class="knapp primar" onclick={() => denne && inn(denne.sti)} disabled={!denne || setter} title="Legg en henvisning til fila i skrivefeltet. Den sendes når du sender." data-test="sett-inn">
          {denne && sattInn.includes(denne.sti) ? 'Sett inn igjen' : 'Sett inn'}
        </button>
        <button class="knapp bred" onclick={lukk} data-test="lukk-sigma">Lukk</button>
        <span class="smal">
          <button type="button" class="knapp ikon" onclick={() => (meny = !meny)} aria-haspopup="menu" aria-expanded={meny} title="Flere valg" aria-label="Flere valg" data-test="sigma-meny">
            <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M3.5 5.5h13M3.5 10h13M3.5 14.5h13" /></svg>
          </button>
          {#if meny}
            <div class="meny" role="menu">
              <button type="button" role="menuitem" class="fare" onclick={() => be('slett')} disabled={!denne || denne.slag === 'overlevering'}>Slett</button>
              <button type="button" role="menuitem" onclick={() => be('lukk')}>Lukk</button>
            </div>
          {/if}
        </span>
      </div>
    </div>
    {#if feil}<p class="feil" data-test="sigma-feil">{feil}</p>{/if}

    <div class="to">
      <div class="venstre">
        <div class="liste" bind:this={listen} role="tabpanel">
          {#if !sigmaer}
            {#if !feil}<p class="dempet tomt">Henter …</p>{/if}
          {:else if treff.length === 0}
            <p class="dempet tomt" data-test="sigma-tomt">
              {#if funnet}
                {@const andre = fane === 'sigma' ? antall.plan : antall.sigma}
                Ingen {fane === 'sigma' ? 'Sigmaer' : 'planer'} passer med «{sok.trim()}».
                {#if andre}
                  <button type="button" class="lenke" onclick={() => (fane = fane === 'sigma' ? 'plan' : 'sigma')}>{andre} {fane === 'sigma' ? (andre === 1 ? 'plan' : 'planer') : andre === 1 ? 'Sigma' : 'Sigmaer'} passer.</button>
                {/if}
              {:else if leter}
                Søker …
              {:else if fane === 'sigma'}
                Prosjektet har ingen Sigmaer ennå. Σ-ut i linjen over samtalen lager en av samtalen, og «Lag en sigma for …» i en samtale lager en om et emne.
              {:else}
                Prosjektet har ingen planer ennå. Arkitekt skriver planen før det kodes.
              {/if}
            </p>
          {/if}
          {#each treff as s (s.sti)}
            <button class="rad" class:valgt={s.sti === valgt} onclick={() => (merket[fane] = s.sti)} ondblclick={() => inn(s.sti)} title={s.sti} data-test="sigma">
              <span class="tittel">
                {#if s.slag === 'sigma'}<span class="tegn" title="Σ skrevet av Ravnkodr">Σ</span>{:else if s.slag === 'plan'}<span class="tegn plan" title="Plan">Δ</span>{/if}
                <strong>{s.tittel}</strong>
              </span>
              <span class="dempet meta">
                <span>{dato(s.dato)}</span>
                {#if nummer(s)}<span>{nummer(s)}</span>{/if}
                {#if s.emne}<span title="En Σ om et emne, skrevet av en agent fordi du ba om den. Den er ikke sammendraget av en samtale.">emne</span>{/if}
                {#if s.kostnad !== null}<span title="Det samtalen kostet">{kostnad(s.kostnad)}</span>{/if}
                {#if s.agenter.length}<span title={s.emne ? 'Agenten som skrev Σ-en' : 'Agentene som var med i samtalen'}>{s.agenter.join(', ')}</span>{/if}
                {#if sattInn.includes(s.sti)}<span class="merke">satt inn</span>{/if}
                {#if s.ulagret}<span class="merke gul" title="Fila ligger i arbeidskopien på raven, men er ikke hos GitHub slik den står nå">ikke hos GitHub</span>{/if}
              </span>
              {#if funnet?.[s.sti]}<span class="dempet utdrag">… {funnet[s.sti]}</span>{/if}
            </button>
          {/each}
        </div>
      </div>

      <div class="hoyre">
        {#if denne}
          <div class="valg">
            <span class="dempet fil" title={denne.sti}>{denne.sti}</span>
            {#if denne.ulagret}
              <span class="luft"></span>
              <span class="dempet">Ikke hos GitHub</span>
              <button class="knapp" onclick={() => lagre(denne)} disabled={lagrer} title="Committer og pusher fila til Prosjektets repo" data-test="lagre-sigma">{lagrer ? 'Lagrer …' : 'Lagre'}</button>
            {/if}
          </div>
          {#if denne.bygger_paa.length}
            <div class="dempet bygger">Bygger på: {denne.bygger_paa.map((b) => b.replace(/^.*\//, '')).join(', ')}</div>
          {/if}
          <div class="tekst" data-test="sigma-tekst">
            {#if tekst[denne.sti] === undefined}
              <p class="dempet">Henter …</p>
            {:else}
              {@html markdown(tekst[denne.sti])}
            {/if}
          </div>
        {:else if sigmaer && treff.length}
          <p class="dempet tomt">Ingen er merket.</p>
        {/if}
      </div>
    </div>
    <div class="dempet fot">
      <span>↑ ↓ flytter · ← → bytter fane · Enter setter inn · / søker · Esc lukker</span>
      <span class="luft"></span>
      <span>{t?.gruppe}/{t?.repo}</span>
    </div>
  </div>
</div>

{#if slettes}
  <Bekreft arbeider={sletter} bekreft={bekreftSlett} avbryt={() => (slettes = null)}>
    <p>{hva(slettes)} <strong>{slettes.tittel}</strong> ({slettes.sti}) slettes fra Prosjektet, i arbeidskopien på raven og hos GitHub.</p>
    {#if slettes.slag === 'plan'}
      {#if slettes.ulagret}
        <p class="advarsel">Planen er ikke hos GitHub slik den står nå. Det som ikke er lagret, kan ikke hentes tilbake.</p>
      {:else}
        <p>Etterpå finnes planen bare i historikken til Git.</p>
      {/if}
    {:else if slettes.emne}
      <p>Etterpå finnes Σ-en bare i historikken til Git.</p>
    {:else if paaRaven.includes(slettes.sti)}
      <p>Samtalen den er laget av, ligger fortsatt på raven og blir stående.</p>
    {:else}
      <p class="advarsel">Samtalen den er laget av, er slettet fra raven. Etterpå finnes Σ-en bare i historikken til Git.</p>
    {/if}
  </Bekreft>
{/if}

<style>
  .sigmaer {
    width: min(1120px, 100%);
    display: flex;
    flex-direction: column;
    height: calc(100vh - var(--stripe) - 64px);
  }
  /* Alt som kan gjøres, står på én linje. */
  .hode {
    display: flex;
    align-items: center;
    gap: 6px 18px;
    border-bottom: 1px solid var(--k15-linje);
    margin-bottom: 14px;
  }
  .hode h2 {
    margin: 0;
    white-space: nowrap;
  }
  .luft {
    flex: 1;
  }
  .faner {
    display: flex;
    gap: 4px;
    align-self: flex-end;
  }
  .faner button {
    font-family: var(--k15-font-heading);
    font-size: 11px;
    letter-spacing: 0.4px;
    text-transform: uppercase;
    white-space: nowrap;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    padding: 8px 12px;
    margin-bottom: -1px;
    color: var(--k15-noytralgraa);
    cursor: pointer;
  }
  .faner button.valgt {
    color: var(--k15-blaagraa-mork);
    border-bottom-color: var(--k15-blaagraa-mork);
  }
  .faner .tegn {
    font-size: 14px;
    text-transform: none;
    letter-spacing: 0;
  }
  .antall {
    display: inline-block;
    min-width: 1ch;
    margin-left: 2px;
    font-variant-numeric: tabular-nums;
  }
  .knapper {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-bottom: 8px;
    min-width: 0;
  }
  .knapp.ikon {
    padding: 0;
    width: 30px;
    height: 30px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
  }
  .knapp.ikon svg {
    width: 16px;
    height: 16px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
  }
  .sok {
    position: relative;
    display: flex;
    min-width: 0;
  }
  .sok .felt {
    width: 240px;
    min-width: 0;
    height: 30px;
    padding-right: 26px;
  }
  .sok .tom {
    position: absolute;
    right: 2px;
    top: 0;
    height: 30px;
    width: 24px;
    background: none;
    border: none;
    font-size: 16px;
    line-height: 1;
    color: var(--k15-noytralgraa);
    cursor: pointer;
  }
  .smal {
    display: none;
    position: relative;
  }
  .meny {
    position: absolute;
    right: 0;
    top: calc(100% + 4px);
    z-index: 2;
    min-width: 140px;
    background: var(--k15-hvit);
    border: 1px solid var(--k15-linje);
    border-radius: 10px;
    padding: 4px;
    box-shadow: 0 10px 30px rgba(78, 71, 64, 0.12);
    display: flex;
    flex-direction: column;
  }
  .meny button {
    text-align: left;
    background: none;
    border: none;
    border-radius: 6px;
    padding: 8px 10px;
    font: inherit;
    cursor: pointer;
  }
  .meny button:hover:not(:disabled) {
    background: var(--k15-flate);
  }
  .meny button.fare {
    color: var(--k15-signal-rod);
  }
  .meny button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .to {
    display: grid;
    grid-template-columns: minmax(260px, 2fr) 3fr;
    gap: 20px;
    min-height: 0;
    flex: 1;
  }
  .venstre,
  .hoyre {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .hoyre {
    border-left: 1px solid var(--k15-linje);
    padding-left: 20px;
  }
  .liste {
    overflow: auto;
    flex: 1;
  }
  .tomt {
    padding: 18px 4px;
  }
  .lenke {
    background: none;
    border: none;
    padding: 0;
    font: inherit;
    color: var(--k15-blaagraa-mork);
    text-decoration: underline;
    cursor: pointer;
  }
  .rad {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 1px;
    text-align: left;
    background: none;
    border: 1px solid transparent;
    border-radius: 8px;
    padding: 7px 10px;
    cursor: pointer;
  }
  .rad + .rad {
    margin-top: 2px;
  }
  .rad:hover {
    background: var(--k15-flate);
  }
  .rad.valgt {
    background: var(--k15-flate);
    border-color: var(--k15-blaagraa-lys);
  }
  .tittel {
    display: flex;
    align-items: baseline;
    gap: 6px;
    min-width: 0;
  }
  .tittel strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tegn {
    flex: none;
    color: var(--k15-signal-gronn);
    font-weight: 600;
  }
  .tegn.plan {
    color: var(--k15-blaagraa-mork);
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 12px;
  }
  .utdrag {
    font-style: italic;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .merke {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 1px;
    background: var(--k15-blaagraa-mork);
    color: var(--k15-hvit);
    border-radius: 999px;
    padding: 0 8px;
    line-height: 1.6;
  }
  .merke.gul {
    background: none;
    color: var(--k15-blaagraa-mork);
    box-shadow: inset 0 0 0 1px var(--k15-signal-gul);
  }
  .valg {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 30px;
  }
  .fil {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .bygger {
    margin-top: 6px;
  }
  .tekst {
    margin-top: 10px;
    overflow: auto;
    flex: 1;
    background: var(--k15-flate);
    border: 1px solid var(--k15-linje);
    border-radius: 8px;
    padding: 4px 16px 12px;
    font-size: 13px;
  }
  .tekst :global(h3) {
    font-size: 15px;
    margin: 14px 0 6px;
  }
  .tekst :global(h4),
  .tekst :global(h5) {
    font-family: var(--k15-font-heading);
    font-weight: 500;
    font-size: 13px;
    color: var(--k15-blaagraa-mork);
    margin: 16px 0 4px;
  }
  .tekst :global(p) {
    margin: 6px 0;
  }
  .tekst :global(ul) {
    margin: 4px 0;
    padding-left: 20px;
  }
  .tekst :global(li.inn) {
    margin-left: 18px;
  }
  .tekst :global(code) {
    font-size: 12px;
    background: var(--k15-hvit);
    border: 1px solid var(--k15-linje);
    border-radius: 4px;
    padding: 0 3px;
  }
  .tekst :global(pre) {
    font-size: 12px;
    white-space: pre-wrap;
    background: var(--k15-hvit);
    border: 1px solid var(--k15-linje);
    border-radius: 6px;
    padding: 8px 10px;
  }
  .fot {
    margin-top: 12px;
    font-size: 11px;
    display: flex;
    gap: 12px;
  }
  /* Smalt vindu: «Sett inn» står, og «Slett» og «Lukk» ligger i menyen.
     Fanene får sin egen linje, og teksten står under lista. */
  @media (max-width: 760px) {
    .hode {
      flex-wrap: wrap;
    }
    .faner {
      order: 3;
      width: 100%;
    }
    .faner button {
      flex: 1;
      padding: 8px 4px;
    }
    .knapper {
      flex: 1;
      justify-content: flex-end;
      padding-bottom: 0;
    }
    .luft {
      display: none;
    }
    .bred {
      display: none;
    }
    .smal {
      display: block;
    }
    .sok {
      flex: 1;
    }
    .sok .felt {
      width: 100%;
    }
    .to {
      grid-template-columns: 1fr;
      grid-template-rows: minmax(120px, 2fr) 3fr;
      gap: 12px;
    }
    .hoyre {
      border-left: none;
      padding-left: 0;
    }
    .fot span:first-child {
      display: none;
    }
  }
</style>
