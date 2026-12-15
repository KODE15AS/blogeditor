<script lang="ts">
  // Stilen for dette innlegget. Standarden er temaet på nettsiden. Det
  // som endres her, gjelder bare dette innlegget, og vises med en gang i
  // editoren, likt i begge modusene.
  import Ikon from '../Ikon.svelte'
  import { lager } from './lager.svelte'
  import { PROFILFARGER, STILVALG, type Stilvalg } from './stil'

  let { lukk }: { lukk: () => void } = $props()

  const stil = $derived(lager.felter.stil ?? {})
  const endret = $derived(Object.keys(stil).length > 0)

  function sett(v: Stilvalg, verdi: string) {
    const ny = { ...stil }
    if (verdi === v.standard || verdi === '') delete ny[v.variabel]
    else ny[v.variabel] = verdi
    lager.sett({ stil: ny })
  }

  const verdi = (v: Stilvalg) => stil[v.variabel] ?? v.standard
</script>

<aside class="stil" data-test="stilpanel">
  <div class="topp">
    <h3>Stil for innlegget</h3>
    <button class="ikon" title="Lukk" aria-label="Lukk" onclick={lukk}><Ikon navn="lukk" /></button>
  </div>
  <p class="dempet">Standarden er temaet på nettsiden. Det du endrer her, gjelder bare dette innlegget.</p>

  {#each STILVALG as g}
    <span class="gruppe">{g.gruppe}</span>
    {#each g.valg as v (v.variabel)}
      <div class="valg" class:overstyrt={v.variabel in stil}>
        <label for="stil{v.variabel}">{v.navn}</label>
        {#if v.slag === 'tall'}
          <input id="stil{v.variabel}" type="range" min={v.min} max={v.maks} step={v.steg} value={verdi(v)} oninput={(e) => sett(v, e.currentTarget.value)} data-test="stil-tall" />
          <span class="tall">{verdi(v).replace('.', ',')}{v.enhet}</span>
        {:else if v.slag === 'farge'}
          <span class="farger">
            {#each PROFILFARGER as f}
              <button class="farge" class:valgt={verdi(v) === f.verdi} style="background: {f.verdi}" title={f.navn} aria-label={f.navn} onclick={() => sett(v, f.verdi)} data-test="stil-farge"></button>
            {/each}
            <input id="stil{v.variabel}" type="color" value={verdi(v)} oninput={(e) => sett(v, e.currentTarget.value)} title="Egen farge" />
          </span>
        {:else}
          <select id="stil{v.variabel}" class="felt" value={verdi(v)} onchange={(e) => sett(v, e.currentTarget.value)} data-test="stil-valg">
            {#each v.valg as x}<option value={x.verdi}>{x.navn}</option>{/each}
          </select>
        {/if}
      </div>
    {/each}
  {/each}

  <button class="knapp" disabled={!endret} onclick={() => lager.sett({ stil: {} })} data-test="stil-tilbake">Som temaet</button>
</aside>

<style>
  .stil {
    position: absolute;
    top: 10px;
    right: 14px;
    z-index: 12;
    width: 300px;
    max-height: calc(100% - 20px);
    overflow: auto;
    background: var(--k15-hvit);
    border: 1px solid var(--k15-linje);
    border-radius: var(--k15-radius-kort);
    box-shadow: 0 10px 30px rgba(78, 71, 64, 0.16);
    padding: 14px 16px 16px;
    font-size: 13px;
  }
  .topp {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h3 {
    margin: 0;
  }
  p {
    margin: 6px 0 0;
  }
  .gruppe {
    display: block;
    font-family: var(--k15-font-heading);
    font-size: 10px;
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    margin: 18px 0 4px;
  }
  .valg {
    display: grid;
    grid-template-columns: 84px 1fr auto;
    align-items: center;
    gap: 8px;
    padding: 5px 0;
  }
  .valg label {
    color: var(--k15-blaagraa-mork);
  }
  .valg.overstyrt label {
    font-weight: 600;
    color: var(--k15-skifer);
  }
  .valg input[type='range'] {
    width: 100%;
    accent-color: var(--k15-beige);
  }
  .valg select,
  .farger {
    grid-column: 2 / 4;
  }
  .tall {
    min-width: 38px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .farger {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .farge {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: 1px solid var(--k15-linje);
    padding: 0;
    cursor: pointer;
  }
  .farge.valgt {
    outline: 2px solid var(--k15-skifer);
    outline-offset: 2px;
  }
  .farger input[type='color'] {
    width: 28px;
    height: 24px;
    padding: 0;
    border: 1px solid var(--k15-linje);
    border-radius: 6px;
    background: none;
    margin-left: auto;
    cursor: pointer;
  }
  .knapp {
    margin-top: 16px;
  }
</style>
