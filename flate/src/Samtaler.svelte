<script lang="ts">
  // Samtalene i Prosjektet som ligger på raven: historikken bak klokken
  // i linjen over samtalen. Én linje per samtale, med deloppgavene
  // regnet inn. Herfra åpnes en samtale i ruten, og den slettes. Σ-ut
  // flytter den til Prosjektets repo, og da er den borte herfra.
  import { onMount } from 'svelte'
  import { kall, type Samtale, type Tilstand } from './api'
  import Bekreft from './Bekreft.svelte'
  import { kostnad, naar } from './tekst'

  let {
    t,
    lukk,
    aapne,
    lagSigma,
    visSigma,
  }: {
    t: Tilstand | null
    lukk: () => void
    aapne: (s: Samtale) => void
    /** Σ-ut for én samtale. Spør først. Svaret er om den ble flyttet. */
    lagSigma: (s: Samtale) => Promise<boolean>
    visSigma: (sti: string) => void
  } = $props()

  let samtaler = $state<Samtale[] | null>(null)
  let feil = $state('')
  let sok = $state('')
  let slettes = $state<Samtale | null>(null)
  let sletter = $state(false)
  /** Samtalen det skrives Σ av nå. */
  let skriver = $state('')
  let sokefelt = $state<HTMLInputElement | null>(null)

  async function les() {
    try {
      samtaler = await kall<Samtale[]>('GET', '/api/samtaler')
      feil = ''
    } catch (e) {
      feil = (e as Error).message
    }
  }

  onMount(() => {
    les()
    sokefelt?.focus()
  })

  const ord = $derived(sok.toLowerCase().split(/\s+/).filter(Boolean))
  const treff = $derived((samtaler ?? []).filter((s) => ord.every((o) => `${s.tittel} ${s.oppdrag} ${s.agenter.join(' ')}`.toLowerCase().includes(o))))
  const sum = $derived((samtaler ?? []).reduce((a, s) => a + s.kostnad, 0))

  async function sigma(s: Samtale) {
    skriver = s.id
    await lagSigma(s)
    skriver = ''
    await les()
  }

  async function bekreftSlett() {
    if (!slettes) return
    sletter = true
    try {
      await kall('DELETE', `/api/samtaler/${encodeURIComponent(slettes.id)}`, { bekreftet: true })
      feil = ''
    } catch (e) {
      feil = (e as Error).message
    }
    sletter = false
    slettes = null
    await les()
  }

  function tast(e: KeyboardEvent) {
    if (e.key === 'Escape' && !slettes && !skriver) {
      e.preventDefault()
      lukk()
    }
  }
</script>

<svelte:window onkeydown={tast} />

<div class="slor" role="presentation" onclick={(e) => e.target === e.currentTarget && lukk()}>
  <div class="dialog samtaler" data-test="samtaler-dialog">
    <div class="hode">
      <h2>Samtaler</h2>
      <span class="dempet">
        {#if t?.aapent}i {t.gruppe}/{t.repo}{:else}uten Prosjekt{/if}{#if samtaler?.length}. {samtaler.length} {samtaler.length === 1 ? 'samtale' : 'samtaler'}, {kostnad(sum)} i alt.{/if}
      </span>
      <span class="luft"></span>
      <button class="knapp" onclick={lukk}>Lukk</button>
    </div>
    <input class="felt" bind:this={sokefelt} bind:value={sok} placeholder="Søk i tittel, oppdrag og agenter" autocomplete="off" spellcheck="false" data-test="samtalesok" />
    {#if feil}<p class="feil" data-test="samtaler-feil">{feil}</p>{/if}

    <div class="liste">
      {#if !samtaler}
        {#if !feil}<p class="dempet tomt">Henter samtalene …</p>{/if}
      {:else if treff.length === 0}
        <p class="dempet tomt">{ord.length ? `Ingen samtaler passer med «${sok.trim()}».` : 'Prosjektet har ingen samtaler ennå.'}</p>
      {/if}
      {#each treff as s (s.id)}
        <div class="rad" class:vises={s.vises} data-test="samtale">
          <button class="om" onclick={() => aapne(s)} title={s.vises ? 'Samtalen står i ruten' : `Åpne samtalen i ruten.\n\n${s.oppdrag}`}>
            <span class="tittel">
              <strong>{s.tittel}</strong>
              {#if s.vises}<span class="merke">vises</span>{/if}
            </span>
            <span class="dempet meta">
              <span>{naar(s.sist)}</span>
              <span>{kostnad(s.kostnad)}</span>
              <span class="agenter">{s.agenter.join(', ')}</span>
            </span>
          </button>
          {#if !t?.aapent}
            <span></span>
          {:else if skriver === s.id}
            <span class="dempet status">Σ-ut …</span>
          {:else}
            <span class="status">
              {#if s.sigma}
                <button class="sigma" class:gammel={!s.sigma.fersk} onclick={() => visSigma(s.sigma!.sti)} title={`Les ${s.sigma.sti}`} data-test="sigma-lenke">
                  Σ {s.sigma.nr ?? ''}
                </button>
              {/if}
              <button
                class="knapp"
                onclick={() => sigma(s)}
                disabled={!!skriver || (s.vises && t.opptatt)}
                title={s.vises && t.opptatt
                  ? 'Samtalen går. Vent til den er ferdig.'
                  : s.sigma?.fersk
                    ? 'Samtalen er alt oppsummert. Sletter den fra raven når Σ-en er hos GitHub.'
                    : s.sigma
                      ? 'Samtalen har fortsatt etter Σ-en. Skriver den samme fila på nytt, og sletter samtalen fra raven.'
                      : 'Oppsummerer samtalen til docs/sigma-historikk/ i Prosjektets repo, og sletter den fra raven.'}
                data-test="lag-sigma">{s.sigma?.fersk ? 'Fullfør' : s.sigma ? 'Oppdater Σ' : 'Lag Σ'}</button>
            </span>
          {/if}
          {#if s.vises}
            <span class="plass"></span>
          {:else}
            <button class="knapp primar" onclick={() => aapne(s)} data-test="aapne-samtale">Åpne</button>
          {/if}
          <button class="knapp fare" onclick={() => (slettes = s)} title="Slett samtalen for godt" data-test="slett-samtale">Slett</button>
        </div>
      {/each}
    </div>
    <div class="dempet fot">Samtalene ligger på raven til de er oppsummert. «Lag Σ» flytter samtalen: Σ-en lagres i docs/sigma-historikk/ i Prosjektets repo hos GitHub, og samtalen slettes herfra.</div>
  </div>
</div>

{#if slettes}
  <Bekreft arbeider={sletter} bekreft={bekreftSlett} avbryt={() => (slettes = null)}>
    <p>Samtalen <strong>{slettes.tittel}</strong> slettes for godt{slettes.deloppgaver ? `, med ${slettes.deloppgaver} ${slettes.deloppgaver === 1 ? 'deloppgave' : 'deloppgaver'}` : ''}. Den kan ikke hentes tilbake.</p>
    {#if slettes.sigma}
      <p>Σ-en i {slettes.sigma.sti} blir stående.</p>
    {:else if t?.aapent}
      <p class="advarsel">Samtalen har ingen Σ. Det som ble bestemt i den, står da ikke noe sted.</p>
    {/if}
  </Bekreft>
{/if}

<style>
  .samtaler {
    width: min(980px, 100%);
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
  .liste {
    margin-top: 10px;
    overflow: auto;
    min-height: 200px;
    flex: 1;
  }
  .tomt {
    padding: 18px 4px;
  }
  .rad {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto 72px auto;
    align-items: center;
    gap: 10px;
    padding: 4px 8px 4px 4px;
    border-radius: 8px;
    border: 1px solid transparent;
  }
  .rad + .rad {
    margin-top: 2px;
  }
  .rad:hover {
    background: var(--k15-flate);
    border-color: var(--k15-linje);
  }
  .rad.vises {
    border-color: var(--k15-blaagraa-lys);
  }
  .om {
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
  .meta {
    display: flex;
    gap: 14px;
    min-width: 0;
    white-space: nowrap;
  }
  .meta .agenter {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .merke {
    flex: none;
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 1px;
    background: var(--k15-blaagraa-mork);
    color: var(--k15-hvit);
    border-radius: 999px;
    padding: 0 8px;
    line-height: 1.6;
  }
  .status {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    justify-content: flex-end;
    white-space: nowrap;
  }
  .sigma {
    background: none;
    border: 1px solid var(--k15-signal-gronn);
    color: var(--k15-signal-gronn);
    border-radius: 999px;
    padding: 2px 10px;
    font-size: 12px;
    cursor: pointer;
    white-space: nowrap;
  }
  .sigma.gammel {
    border-color: var(--k15-signal-gul);
    color: var(--k15-signal-gul);
  }
  .sigma:hover {
    background: var(--k15-hvit);
    text-decoration: underline;
  }
  .plass {
    display: block;
  }
  .rad .primar {
    width: 72px;
    padding-left: 0;
    padding-right: 0;
  }
  .fot {
    margin-top: 12px;
  }
  @media (max-width: 760px) {
    .rad {
      grid-template-columns: minmax(0, 1fr) auto;
    }
  }
</style>
