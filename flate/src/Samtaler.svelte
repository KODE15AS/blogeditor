<script lang="ts">
  // Tidligere samtaler med agentene: historikken bak klokken i linjen
  // over samtalen. Herfra åpnes en samtale i ruten, og den slettes.
  import { onMount } from 'svelte'
  import { kall, type Samtale } from './api'
  import Bekreft from './Bekreft.svelte'
  import { kostnad, naar } from './tekst'

  let { lukk, aapne }: { lukk: () => void; aapne: (s: Samtale) => void } = $props()

  let samtaler = $state<Samtale[] | null>(null)
  let feil = $state('')
  let sok = $state('')
  let slettes = $state<Samtale | null>(null)
  let sletter = $state(false)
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
    if (e.key === 'Escape' && !slettes) {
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
      <span class="luft"></span>
      <button class="knapp" onclick={lukk}>Lukk</button>
    </div>
    <input class="felt" bind:this={sokefelt} bind:value={sok} placeholder="Søk i samtalene" autocomplete="off" spellcheck="false" data-test="samtalesok" />
    {#if feil}<p class="feil" data-test="samtaler-feil">{feil}</p>{/if}

    <div class="liste">
      {#if !samtaler}
        {#if !feil}<p class="dempet tomt">Henter samtalene …</p>{/if}
      {:else if treff.length === 0}
        <p class="dempet tomt">{ord.length ? `Ingen samtaler passer med «${sok.trim()}».` : 'Ingen samtaler ennå.'}</p>
      {/if}
      {#each treff as s (s.id)}
        <div class="rad" class:vises={s.vises} data-test="samtale">
          <button class="om" onclick={() => aapne(s)} title={s.vises ? 'Samtalen står i ruten' : `Åpne samtalen.\n\n${s.oppdrag}`}>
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
          <button class="knapp fare" onclick={() => (slettes = s)} title="Slett samtalen for godt" data-test="slett-samtale">Slett</button>
        </div>
      {/each}
    </div>
  </div>
</div>

{#if slettes}
  <Bekreft arbeider={sletter} bekreft={bekreftSlett} avbryt={() => (slettes = null)}>
    <p>Samtalen <strong>{slettes.tittel}</strong> slettes for godt. Innlegget endres ikke.</p>
  </Bekreft>
{/if}

<style>
  .samtaler {
    width: min(760px, 100%);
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
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 10px;
    padding: 4px 8px 4px 4px;
    border-radius: 8px;
    border: 1px solid transparent;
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
</style>
