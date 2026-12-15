<script lang="ts">
  // Linjen over samtalen. Den gjelder samtalen: tittelen, agenten, ny
  // samtale, historikken, «Last opp fil», Σ-inn og Σ-ut. Stripen øverst
  // gjelder Prosjektet og websiden.
  import type { Tilstand } from './api'

  let {
    t,
    skriverSigma,
    lasterOpp,
    ny,
    historikk,
    lastOpp,
    sigmaInn,
    sigmaUt,
    velgAgent,
  }: {
    t: Tilstand | null
    /** Σ-ut går nå. */
    skriverSigma: boolean
    /** En opplasting går nå. */
    lasterOpp: boolean
    ny: () => void
    historikk: () => void
    /** Legger filene i innboksen til Prosjektet, og henvisningen i skrivefeltet. */
    lastOpp: (filer: File[]) => void
    sigmaInn: () => void
    /** Flytter samtalen til Prosjektets repo. Spør først. */
    sigmaUt: () => void
    velgAgent: (modus: string) => void
  } = $props()

  const denne = $derived(t?.denne ?? null)
  const agenten = $derived(t?.agenter.find((a) => a.modus === t?.agent))
  const sigma = $derived(denne?.sigma ?? null)

  // Fildialogen til nettleseren. Knappen i Zoo Code åpner VS Code sin,
  // som ikke kan lukkes, og er skjult (hugr/blankt-ui.py).
  let velger = $state<HTMLInputElement | null>(null)

  function valgt(e: Event & { currentTarget: HTMLInputElement }) {
    const filer = Array.from(e.currentTarget.files ?? [])
    // Tømmes, så den samme fila kan velges en gang til.
    e.currentTarget.value = ''
    if (filer.length) lastOpp(filer)
  }

  const omOpp = $derived(
    !t?.aapent
      ? 'Last opp fil: åpne et Prosjekt først'
      : lasterOpp
        ? 'Laster opp …'
        : 'Last opp fil: dokument, PDF eller bilde til samtalen. Fila legges hos Ravnkodr, ikke i Prosjektets repo, og henvisningen settes inn i skrivefeltet.',
  )
  const omInn = $derived(!t?.aapent ? 'Σ-inn: åpne et Prosjekt først' : 'Σ-inn: sett en Σ eller en plan fra Prosjektet inn i samtalen')
  const omUt = $derived(
    !t?.aapent
      ? 'Σ-ut: åpne et Prosjekt først'
      : !denne
        ? 'Σ-ut: samtalen er tom'
        : skriverSigma
          ? 'Skriver Σ …'
          : t.opptatt
            ? 'Σ-ut: samtalen går. Vent til den er ferdig.'
            : sigma?.fersk
              ? `Σ-ut: samtalen er alt oppsummert i ${sigma.sti}. Slett den fra raven.`
              : sigma
                ? `Σ-ut: skriv ${sigma.sti} på nytt, og slett samtalen fra raven`
                : 'Σ-ut: oppsummer samtalen til docs/sigma-historikk/ i Prosjektets repo, og slett den fra raven',
  )
</script>

<div class="linje" data-test="samtalelinje">
  <div class="hva">
    <span class="tittel" class:tom={!denne} title={denne ? denne.oppdrag : 'Skriv oppdraget i feltet nederst'} data-test="samtaletittel">{denne ? denne.tittel : 'Ny samtale'}</span>
    <span class="under">
      {#if t?.samtale === 'velg'}
        <select value={t.agent} onchange={(e) => velgAgent(e.currentTarget.value)} title={agenten ? `${agenten.gjor} (${agenten.modell})` : 'Agenten neste samtale starter hos'} data-test="agent">
          {#each t.agenter as a}
            <option value={a.modus}>{a.navn}</option>
          {/each}
        </select>
      {:else if agenten}
        <span title={`${agenten.gjor} (${agenten.modell})`} data-test="agent">{agenten.navn}</span>
      {/if}
      {#if t?.opptatt}<span class="arbeider" title="En samtale går">arbeider …</span>{/if}
    </span>
  </div>

  <button class="ikon" onclick={ny} title="Ny samtale. Den som står her, ligger i historikken." aria-label="Ny samtale" data-test="ny-samtale">
    <svg viewBox="0 0 20 20" aria-hidden="true">
      <path d="M11 3.5H5A1.5 1.5 0 0 0 3.5 5v10A1.5 1.5 0 0 0 5 16.5h10a1.5 1.5 0 0 0 1.5-1.5V9" />
      <path d="M14.6 2.9a1.4 1.4 0 0 1 2 2L10 11.5l-2.7.7.7-2.7z" />
    </svg>
  </button>
  <button class="ikon" onclick={historikk} title="Samtalene som ligger på raven: se, åpne, lag Σ og slett" aria-label="Samtaler" data-test="samtaler">
    <svg viewBox="0 0 20 20" aria-hidden="true">
      <path d="M3.6 10a6.4 6.4 0 1 0 2-4.6" />
      <path d="M3.4 2.8v3h3" />
      <path d="M10 6.4V10l2.4 1.6" />
    </svg>
  </button>
  <span class="skille"></span>
  <button class="ikon" class:gaar={lasterOpp} onclick={() => velger?.click()} disabled={!t?.aapent || lasterOpp} title={omOpp} aria-label="Last opp fil" data-test="last-opp">
    <!-- Et ark med brettet hjørne og en pil opp. -->
    <svg viewBox="0 0 20 20" aria-hidden="true">
      <path d="M11.5 2.5H6A1.5 1.5 0 0 0 4.5 4v12A1.5 1.5 0 0 0 6 17.5h8a1.5 1.5 0 0 0 1.5-1.5V6.5z" />
      <path d="M11.5 2.5v4h4" />
      <path d="M10 14.6V9.6" />
      <path d="M7.8 11.7 10 9.5l2.2 2.2" />
    </svg>
  </button>
  <input bind:this={velger} class="skjult" type="file" multiple onchange={valgt} tabindex="-1" aria-hidden="true" data-test="last-opp-filer" />
  <button class="ikon sigma" onclick={sigmaInn} disabled={!t?.aapent} title={omInn} aria-label="Sigma inn" data-test="sigma-inn">
    <svg viewBox="0 0 28 20" aria-hidden="true">
      <path d="M12.5 5.4V3.5h-9l5.2 6.5-5.2 6.5h9v-1.9" />
      <path d="M20.5 3.5v11.6" />
      <path d="M16.6 11.4l3.9 3.9 3.9-3.9" />
    </svg>
  </button>
  <button class="ikon sigma" class:gaar={skriverSigma} onclick={sigmaUt} disabled={!t?.aapent || !denne || skriverSigma || t.opptatt} title={omUt} aria-label="Sigma ut" data-test="sigma-ut">
    <svg viewBox="0 0 28 20" aria-hidden="true">
      <path d="M12.5 5.4V3.5h-9l5.2 6.5-5.2 6.5h9v-1.9" />
      <path d="M20.5 16.5V4.9" />
      <path d="M16.6 8.6l3.9-3.9 3.9 3.9" />
    </svg>
  </button>
</div>

<style>
  .linje {
    flex: none;
    height: var(--linje);
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 0 8px 0 12px;
    background: var(--k15-hvit);
    border-bottom: 1px solid var(--k15-linje);
  }
  .hva {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
    line-height: 1.25;
    margin-right: 8px;
  }
  .tittel {
    font-weight: 600;
    font-size: 13px;
    color: var(--k15-skifer);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tittel.tom {
    font-weight: 400;
    color: var(--k15-noytralgraa);
  }
  .under {
    display: flex;
    align-items: center;
    gap: 8px;
    font-family: var(--k15-font-heading);
    font-size: 9px;
    letter-spacing: 1.4px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    white-space: nowrap;
  }
  .under select {
    border: none;
    background: none;
    padding: 0;
    font: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    color: var(--k15-blaagraa-mork);
    cursor: pointer;
  }
  .arbeider {
    color: var(--k15-signal-gul);
  }
  .ikon {
    flex: none;
    height: 30px;
    min-width: 30px;
    padding: 0 5px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: none;
    border: 1px solid transparent;
    border-radius: 8px;
    color: var(--k15-blaagraa-mork);
    cursor: pointer;
  }
  .ikon:hover:not(:disabled) {
    background: var(--k15-flate);
    border-color: var(--k15-linje);
  }
  .ikon:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }
  .ikon svg {
    height: 18px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .ikon.sigma svg {
    height: 19px;
  }
  .ikon.gaar:disabled {
    opacity: 1;
    color: var(--k15-signal-gul);
    animation: puls 1.2s ease-in-out infinite;
  }
  .skjult {
    display: none;
  }
  .skille {
    flex: none;
    width: 1px;
    height: 18px;
    background: var(--k15-linje);
    margin: 0 5px;
  }
  @keyframes puls {
    50% {
      opacity: 0.4;
    }
  }
</style>
