<script lang="ts">
  // Linjen over samtalen: tittelen, agenten, ny samtale, historikken og
  // «Last opp fil». Det som brukes ofte, står her. Resten ligger i
  // Innstillinger.
  import type { Tilstand } from './api'

  let {
    t,
    lasterOpp,
    ny,
    historikk,
    lastOpp,
    velgAgent,
  }: {
    t: Tilstand | null
    /** En opplasting går nå. */
    lasterOpp: boolean
    ny: () => void
    historikk: () => void
    /** Legger filene i innboksen, og henvisningen i skrivefeltet. */
    lastOpp: (filer: File[]) => void
    velgAgent: (modus: string) => void
  } = $props()

  const denne = $derived(t?.denne ?? null)
  const agenten = $derived(t?.agenter.find((a) => a.modus === t?.agent))

  // Fildialogen til nettleseren. Knappen i Zoo Code åpner VS Code sin,
  // som ikke kan lukkes, og er skjult (hugr/blankt-ui.py).
  let velger = $state<HTMLInputElement | null>(null)

  function valgt(e: Event & { currentTarget: HTMLInputElement }) {
    const filer = Array.from(e.currentTarget.files ?? [])
    // Tømmes, så den samme fila kan velges en gang til.
    e.currentTarget.value = ''
    if (filer.length) lastOpp(filer)
  }
</script>

<div class="linje" data-test="samtalelinje">
  <div class="hva">
    <span class="tittel" class:tom={!denne} title={denne ? denne.oppdrag : 'Skriv hva du vil ha hjelp til, i feltet nederst'} data-test="samtaletittel">{denne ? denne.tittel : 'Ny samtale'}</span>
    <span class="under">
      {#if t?.samtale === 'velg'}
        <select value={t.agent} onchange={(e) => velgAgent(e.currentTarget.value)} title={agenten ? agenten.gjor : 'Agenten neste samtale starter hos'} data-test="agent">
          {#each t.agenter as a}
            <option value={a.modus}>{a.navn}</option>
          {/each}
        </select>
      {:else if agenten}
        <span title={agenten.gjor} data-test="agent">{agenten.navn}</span>
      {/if}
      {#if t?.opptatt}<span class="arbeider" title="Agenten arbeider">arbeider …</span>{/if}
    </span>
  </div>

  <button class="ikon" onclick={ny} title="Ny samtale. Den som står her, ligger i historikken." aria-label="Ny samtale" data-test="ny-samtale">
    <svg viewBox="0 0 20 20" aria-hidden="true">
      <path d="M11 3.5H5A1.5 1.5 0 0 0 3.5 5v10A1.5 1.5 0 0 0 5 16.5h10a1.5 1.5 0 0 0 1.5-1.5V9" />
      <path d="M14.6 2.9a1.4 1.4 0 0 1 2 2L10 11.5l-2.7.7.7-2.7z" />
    </svg>
  </button>
  <button class="ikon" onclick={historikk} title="Tidligere samtaler" aria-label="Samtaler" data-test="samtaler">
    <svg viewBox="0 0 20 20" aria-hidden="true">
      <path d="M3.6 10a6.4 6.4 0 1 0 2-4.6" />
      <path d="M3.4 2.8v3h3" />
      <path d="M10 6.4V10l2.4 1.6" />
    </svg>
  </button>
  <button
    class="ikon"
    class:gaar={lasterOpp}
    onclick={() => velger?.click()}
    disabled={lasterOpp}
    title={lasterOpp ? 'Laster opp …' : 'Last opp fil til samtalen: notater, Word, PDF eller bilde. Agenten leser den.'}
    aria-label="Last opp fil"
    data-test="last-opp"
  >
    <svg viewBox="0 0 20 20" aria-hidden="true">
      <path d="M11.5 2.5H6A1.5 1.5 0 0 0 4.5 4v12A1.5 1.5 0 0 0 6 17.5h8a1.5 1.5 0 0 0 1.5-1.5V6.5z" />
      <path d="M11.5 2.5v4h4" />
      <path d="M10 14.6V9.6" />
      <path d="M7.8 11.7 10 9.5l2.2 2.2" />
    </svg>
  </button>
  <input bind:this={velger} class="skjult" type="file" multiple onchange={valgt} tabindex="-1" aria-hidden="true" data-test="last-opp-filer" />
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
  .ikon.gaar:disabled {
    opacity: 1;
    color: var(--k15-signal-gul);
    animation: puls 1.2s ease-in-out infinite;
  }
  .skjult {
    display: none;
  }
  @keyframes puls {
    50% {
      opacity: 0.4;
    }
  }
</style>
