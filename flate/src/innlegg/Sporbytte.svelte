<script lang="ts">
  // Flytter innlegget til det andre sporet, eller lager et nytt innlegg
  // med dette som utgangspunkt. Bytter sporet, kan Redaktøren skrive
  // teksten om fra fremtid til fortid, eller omvendt: da starter en ny
  // samtale, og endringen kan angres som alt agentene gjør.
  import { onMount } from 'svelte'
  import { kall } from '../api'
  import { lager } from './lager.svelte'
  import { medSpor, omskriving, SPOR, sporFor, tidsbytte, type Spor } from './spor'

  let {
    hva,
    til,
    lukk,
    meld,
  }: {
    hva: 'flytt' | 'forgren'
    /** Sporet innlegget flyttes til. Ved forgrening: sporet som er valgt først. */
    til?: Spor
    lukk: () => void
    meld: (melding: string, erFeil?: boolean) => void
  } = $props()

  const fra = sporFor(lager.felter.kategorier, lager.kategoriliste)
  // svelte-ignore state_referenced_locally
  let valgt = $state<Spor>(til ?? fra ?? SPOR[0])
  let skrivOm = $state(true)
  let arbeider = $state(false)
  const bytter = $derived(!!fra && fra.slug !== valgt.slug)
  const publisert = lager.felter.status === 'publish'

  let okKnapp = $state<HTMLButtonElement | null>(null)
  onMount(() => okKnapp?.focus())

  async function utfor() {
    arbeider = true
    try {
      const kategorier = await medSpor(lager.felter.kategorier, valgt)
      if (hva === 'flytt') lager.sett({ kategorier })
      else await lager.forgren(kategorier)
    } catch (e) {
      meld((e as Error).message, true)
      arbeider = false
      return
    }
    const gjort = hva === 'flytt' ? `Innlegget er flyttet til «${valgt.navn}».` : `Nytt innlegg i «${valgt.navn}», laget fra det forrige.`
    if (fra && bytter && skrivOm) {
      try {
        await kall('POST', '/api/oppdrag', { tekst: omskriving(fra, valgt, hva === 'forgren'), modus: 'redaktor' })
        window.dispatchEvent(new Event('blogeditor-vis-samtale'))
        meld(`${gjort} Redaktøren skriver det om ${tidsbytte(fra, valgt)} i samtalen. Se over før du lagrer.`)
      } catch (e) {
        meld(`${gjort} Redaktøren fikk ikke oppdraget: ${(e as Error).message}`, true)
      }
    } else {
      meld(`${gjort} Lagre når du er klar.`)
    }
    arbeider = false
    lukk()
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && !arbeider && (e.preventDefault(), lukk())} />

<div class="slor over" role="presentation" onclick={(e) => e.target === e.currentTarget && !arbeider && lukk()}>
  <div class="dialog sporbytte" role="dialog" aria-modal="true" aria-labelledby="sporbytte-tittel" data-test="sporbytte">
    {#if hva === 'flytt'}
      <h2 id="sporbytte-tittel">Flytte til «{valgt.navn}»?</h2>
      <p>Innlegget flyttes fra «{fra?.navn}» til «{valgt.navn}», og du redigerer videre der.</p>
      {#if publisert}<p class="dempet">Flyttingen blir synlig på nettstedet når du trykker «Oppdater».</p>{/if}
    {:else}
      <h2 id="sporbytte-tittel">Nytt innlegg fra dette</h2>
      <p>Tittelen, teksten, bildene og utdraget blir med. Innlegget du har åpent, røres ikke.</p>
      <div class="segment" role="radiogroup" aria-label="Sporet til det nye innlegget" data-test="sporbytte-spor">
        {#each SPOR as s (s.slug)}
          <button role="radio" aria-checked={valgt.slug === s.slug} class:valgt={valgt.slug === s.slug} onclick={() => (valgt = s)} disabled={arbeider}>{s.navn}</button>
        {/each}
      </div>
    {/if}

    {#if fra && bytter}
      <fieldset class="valg" disabled={arbeider} data-test="sporbytte-tid">
        <legend>Teksten</legend>
        <label><input type="radio" bind:group={skrivOm} value={true} /> La Redaktøren skrive den om {tidsbytte(fra, valgt)}</label>
        <label><input type="radio" bind:group={skrivOm} value={false} /> Behold teksten som den er</label>
      </fieldset>
    {/if}

    <div class="knapper">
      <button class="knapp" onclick={lukk} disabled={arbeider} data-test="sporbytte-avbryt">Avbryt</button>
      <button class="knapp primar" bind:this={okKnapp} onclick={utfor} disabled={arbeider} data-test="sporbytte-ok">
        {arbeider ? 'Et øyeblikk …' : hva === 'flytt' ? 'Flytt' : 'Lag nytt innlegg'}
      </button>
    </div>
  </div>
</div>

<style>
  .slor.over {
    z-index: 25;
    align-items: center;
  }
  .sporbytte {
    width: min(480px, 100%);
  }
  .sporbytte h2 {
    margin: 0 0 10px;
    font-size: 18px;
  }
  .sporbytte p {
    margin: 0 0 10px;
  }
  .segment {
    display: inline-flex;
    margin: 4px 0 12px;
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
  .valg {
    border: 1px solid var(--k15-linje);
    border-radius: 8px;
    padding: 8px 12px 10px;
    margin: 4px 0 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .valg legend {
    font-family: var(--k15-font-heading);
    font-size: 11px;
    letter-spacing: 2px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    padding: 0 4px;
  }
  .valg label {
    display: flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
  }
</style>
