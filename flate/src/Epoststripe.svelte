<script lang="ts">
  // Stripen over samtalen når det ligger e-post til Autoblog og venter
  // (autoblog@kode15.no). Ett klikk viser brevet. Derfra starter et
  // menneske Autoblog, eller legger brevet bort: hvem som helst kan
  // sende e-post til adressen, så ingenting behandles før noen har sett
  // avsender og emne.
  import { kall, type Brev, type BrevMedTekst, type Tilstand } from './api'
  import Bekreft from './Bekreft.svelte'
  import { leggBort, startAutoblog } from './epost'
  import { lager } from './innlegg/lager.svelte'
  import { SPOR, type Spor } from './innlegg/spor'
  import { naar, navnFra } from './tekst'

  let {
    t,
    meld,
  }: {
    t: Tilstand | null
    meld: (melding: string, erFeil?: boolean) => void
  } = $props()

  /** «i dag 12:03». Tom når brevet ikke har dato. */
  const sendt = (b: Brev) => (b.dato ? naar(Date.parse(b.dato)) : '')

  /** Så mange brev vises i stripen. Resten telles. */
  const VISES = 3
  const brevene = $derived(t?.epost ?? [])

  let valgt = $state<Brev | null>(null)
  let tekst = $state<BrevMedTekst | null>(null)
  let lesefeil = $state('')
  let spor = $state<Spor>(SPOR[1])
  let steg = $state('')
  let bekrefterBort = $state(false)
  let leggerBort = $state(false)

  // Det som hindrer start, sagt til den som skal trykke.
  const hinder = $derived(
    t?.opptatt
      ? 'En agent arbeider. Vent til den er ferdig, eller start en ny samtale.'
      : t && !t.opper
        ? 'Agentene svarer ikke: nøkkelen til Opper er ikke levert.'
        : lager.wpFeil
          ? 'Får ikke kontakt med WordPress, så bildene kan ikke lastes opp.'
          : lager.lasterOpp > 0
            ? 'Et bilde lastes opp. Vent litt.'
            : '',
  )

  async function vis(b: Brev) {
    valgt = b
    tekst = null
    lesefeil = ''
    try {
      const svar = await kall<BrevMedTekst>('GET', `/api/epost/${b.uid}`)
      if (valgt?.uid === b.uid) tekst = svar
    } catch (e) {
      if (valgt?.uid === b.uid) lesefeil = (e as Error).message
    }
  }

  function lukk() {
    if (steg || leggerBort) return
    valgt = null
    bekrefterBort = false
  }

  async function start() {
    const b = valgt
    if (!b || steg) return
    try {
      const sagt = await startAutoblog(b, spor, (hva) => (steg = hva))
      steg = ''
      valgt = null
      meld(['Autoblog har fått brevet, og arbeider i samtalen. Utkastet ligger her når det er ferdig.', ...sagt].join(' '), sagt.length > 0)
    } catch (e) {
      steg = ''
      meld((e as Error).message, true)
    }
  }

  async function bort() {
    const b = valgt
    if (!b) return
    leggerBort = true
    try {
      await leggBort(b)
      valgt = null
      meld('Brevet er lagt bort. Det ligger i mappen «Levert» i postboksen.')
    } catch (e) {
      meld((e as Error).message, true)
    }
    leggerBort = false
    bekrefterBort = false
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && valgt && !bekrefterBort && (e.preventDefault(), lukk())} />

{#if brevene.length}
  <div class="stripe" data-test="epost">
    <span class="merke">E-post til Autoblog{brevene.length > 1 ? ` · ${brevene.length}` : ''}</span>
    {#each brevene.slice(0, VISES) as b (b.uid)}
      <button class="brev" onclick={() => vis(b)} title="Les brevet, og start Autoblog" data-test="epost-brev">
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <path d="M3 5h14v10H3z" />
          <path d="m3.4 5.6 6.600 5.400 6.600-5.400" />
        </svg>
        <span class="om">
          <span class="emne">{b.emne}</span>
          <span class="fra">{navnFra(b.fra)}{b.vedlegg.length ? ` · ${b.vedlegg.length} vedlegg` : ''}{sendt(b) ? ` · ${sendt(b)}` : ''}</span>
        </span>
        <span class="aapne">Åpne</span>
      </button>
    {/each}
    {#if brevene.length > VISES}
      <span class="flere" data-test="epost-flere">{brevene.length - VISES} til venter. De kommer fram når disse er tatt.</span>
    {/if}
  </div>
{/if}

{#if valgt}
  <div class="slor" role="presentation" onclick={(e) => e.target === e.currentTarget && lukk()}>
    <div class="dialog brevdialog" role="dialog" aria-modal="true" aria-labelledby="brev-tittel" data-test="epost-dialog">
      <p class="merke">E-post til Autoblog</p>
      <h2 id="brev-tittel">{valgt.emne}</h2>
      <dl>
        <dt>Fra</dt>
        <dd data-test="epost-fra">{valgt.fra || 'ukjent avsender'}</dd>
        {#if sendt(valgt)}
          <dt>Sendt</dt>
          <dd>{sendt(valgt)}</dd>
        {/if}
        {#if valgt.vedlegg.length}
          <dt>Vedlegg</dt>
          <dd data-test="epost-vedlegg">{valgt.vedlegg.map((v) => v.navn).join(', ')}</dd>
        {/if}
      </dl>
      <p class="dempet avsender">Avsenderen står slik brevet selv oppgir den. Kjenner du ikke igjen brevet, legg det bort.</p>

      {#if lesefeil}
        <p class="feil" data-test="epost-lesefeil">Brevet lot seg ikke lese: {lesefeil}</p>
      {:else if !tekst}
        <p class="dempet">Henter brevet …</p>
      {:else if tekst.tekst.trim()}
        <pre class="logg" data-test="epost-tekst">{tekst.tekst.trim()}</pre>
        {#if tekst.kuttet}<p class="dempet">Brevet er lengre enn dette. Resten kom ikke med.</p>{/if}
      {:else}
        <p class="dempet" data-test="epost-tekst">Brevet har ingen tekst.</p>
      {/if}

      <div class="start">
        <span class="ledetekst">Nytt innlegg i</span>
        <div class="segment" role="radiogroup" aria-label="Sporet til det nye innlegget" data-test="epost-spor">
          {#each SPOR as s (s.slug)}
            <button role="radio" aria-checked={spor.slug === s.slug} class:valgt={spor.slug === s.slug} onclick={() => (spor = s)} disabled={!!steg}>{s.navn}</button>
          {/each}
        </div>
      </div>
      <p class="dempet">
        Autoblog lager et nytt innlegg av brevet, med bildene satt inn, og lagrer det som utkast. Passer det andre sporet bedre, bytter Autoblog. Du ser over og publiserer selv. Innlegget
        du har åpent, tas vare på.
      </p>
      {#if hinder && !steg}<p class="hinder" data-test="epost-hinder">{hinder}</p>{/if}

      <div class="knapper">
        <button class="knapp fare bort" onclick={() => (bekrefterBort = true)} disabled={!!steg} title="Legg brevet bort uten å starte Autoblog" data-test="epost-bort">Legg bort</button>
        <button class="knapp" onclick={lukk} disabled={!!steg} data-test="epost-avbryt">Lukk</button>
        <button class="knapp primar" onclick={start} disabled={!!steg || !!hinder} data-test="epost-start">{steg || 'Start Autoblog'}</button>
      </div>
    </div>
  </div>
{/if}

{#if valgt && bekrefterBort}
  <Bekreft tittel="Legge brevet bort?" ok="Legg bort" arbeiderTekst="Legger bort …" arbeider={leggerBort} bekreft={bort} avbryt={() => (bekrefterBort = false)}>
    <p>Autoblog startes ikke. Brevet slettes ikke: det flyttes til mappen «Levert» i postboksen autoblog@kode15.no.</p>
  </Bekreft>
{/if}

<style>
  .stripe {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 10px 9px;
    background: var(--k15-flate);
    border-bottom: 1px solid var(--k15-beige);
  }
  .merke {
    margin: 0;
    font-family: var(--k15-font-heading);
    font-size: 9px;
    letter-spacing: 1.4px;
    text-transform: uppercase;
    color: var(--k15-blaagraa-mork);
    padding-left: 2px;
  }
  .brev {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    min-width: 0;
    padding: 6px 8px 6px 9px;
    border: 1px solid var(--k15-linje);
    border-radius: 10px;
    background: var(--k15-hvit);
    color: var(--k15-skifer);
    text-align: left;
    cursor: pointer;
  }
  .brev:hover {
    border-color: var(--k15-beige);
  }
  .brev svg {
    flex: none;
    height: 18px;
    fill: none;
    stroke: var(--k15-blaagraa-mork);
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .om {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.3;
  }
  .emne {
    font-weight: 600;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .fra {
    font-size: 11px;
    color: var(--k15-noytralgraa);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .aapne {
    flex: none;
    border-radius: var(--k15-radius-knapp);
    background: var(--k15-beige);
    color: var(--k15-hvit);
    font-family: var(--k15-font-heading);
    font-size: 10px;
    letter-spacing: 0.4px;
    text-transform: uppercase;
    padding: 3px 11px;
  }
  .flere {
    font-size: 11px;
    color: var(--k15-noytralgraa);
    padding-left: 2px;
  }
  .brevdialog h2 {
    margin: 4px 0 12px;
    font-size: 20px;
    overflow-wrap: anywhere;
  }
  .brevdialog .merke {
    padding: 0;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 3px 14px;
    margin: 0 0 6px;
  }
  dt {
    font-family: var(--k15-font-heading);
    font-size: 10px;
    letter-spacing: 1.4px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    padding-top: 3px;
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .avsender {
    margin: 0 0 12px;
    font-size: 12px;
  }
  .brevdialog pre.logg {
    font-family: inherit;
    font-size: 13px;
    max-height: 34vh;
  }
  .start {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 12px;
    margin: 16px 0 8px;
  }
  .ledetekst {
    font-family: var(--k15-font-heading);
    font-size: 10px;
    letter-spacing: 1.4px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
  }
  .segment {
    display: inline-flex;
    border: 0.8px solid var(--k15-blaagraa-mork);
    border-radius: var(--k15-radius-knapp);
    overflow: hidden;
  }
  .segment button {
    border: none;
    background: var(--k15-hvit);
    padding: 5px 14px;
    font-family: var(--k15-font-heading);
    font-size: 12px;
    color: var(--k15-blaagraa-mork);
    cursor: pointer;
  }
  .segment button + button {
    border-left: 0.8px solid var(--k15-blaagraa-mork);
  }
  .segment button.valgt {
    background: var(--k15-blaagraa-mork);
    color: var(--k15-hvit);
  }
  .brevdialog p {
    margin: 0 0 8px;
  }
  .hinder {
    color: var(--k15-signal-gul);
  }
  .knapper .bort {
    margin-right: auto;
  }
</style>
