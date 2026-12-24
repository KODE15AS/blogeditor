<script lang="ts">
  // Stripen over et innlegg som er et forslag fra en agent: et utkast
  // Autoblog har laget av et brev, eller en ny versjon en agent har
  // laget av et innlegg. Agentene publiserer aldri, så her står valgene
  // til skribenten samlet: sporet, og om forslaget skal publiseres,
  // ligge som utkast eller slettes.
  import type { Meld } from '../api'
  import { lager } from './lager.svelte'
  import { medSpor, SPOR, sporFor, type Spor } from './spor'
  import Sporbytte from './Sporbytte.svelte'

  let {
    opptatt,
    kanIkke,
    publiser,
    slett,
    meld,
  }: {
    /** En agent arbeider i samtalen. */
    opptatt: boolean
    /** Grunnen til at denne brukeren ikke kan publisere. Tom: kan. */
    kanIkke: string
    /** Åpner spørsmålet om publisering. */
    publiser: () => void
    /** Åpner spørsmålet om sletting. */
    slett: () => void
    meld: Meld
  } = $props()

  const f = $derived(lager.felter.forslag)
  const sporet = $derived(sporFor(lager.felter.kategorier, lager.kategoriliste))
  let flyttTil = $state<Spor | null>(null)
  let arbeider = $state(false)

  const hva = $derived(f?.emne ? 'Forslag fra Autoblog' : f?.original ? 'Ny versjon fra en agent' : 'Forslag fra en agent')
  const opphav = $derived(
    f?.emne ? `Laget av brevet «${f.emne}»${f.fra ? ` fra ${f.fra}` : ''}.` : f?.original ? `Laget av «${f.original}», som står urørt.` : '',
  )
  const venter = $derived(opptatt ? 'Agenten arbeider. Vent til den er ferdig.' : '')

  async function velg(s: Spor) {
    if (sporet?.slug === s.slug) return
    // Fra et spor til det andre: Tekst kan skrive om tiden (Sporbytte).
    if (sporet) {
      flyttTil = s
      return
    }
    try {
      lager.sett({ kategorier: await medSpor(lager.felter.kategorier, s) })
    } catch (e) {
      meld(`Fikk ikke lagt innlegget i «${s.navn}»: ${(e as Error).message}`, true)
    }
  }

  async function behold() {
    arbeider = true
    try {
      if (lager.ulagret || lager.felter.status === 'ny') await lager.lagre()
      await lager.settForslag(null)
      meld(`Forslaget ligger som utkast${sporet ? ` i «${sporet.navn}»` : ''}. Du finner det under «Innlegg».`)
    } catch (e) {
      meld((e as Error).message, true)
    }
    arbeider = false
  }
</script>

<div class="forslag" role="region" aria-label={hva} data-test="forslag">
  <div class="om">
    <span class="hva">{hva}</span>
    <span class="tekst">
      {opphav}
      {#if opptatt}
        Agenten arbeider med det nå.
      {:else}
        Det er et utkast, og ikke publisert. Velg sporet, og om det skal publiseres.
      {/if}
    </span>
  </div>
  <div class="valg">
    <div class="segment" role="radiogroup" aria-label="Sporet forslaget legges i" data-test="forslag-spor">
      {#each SPOR as s (s.slug)}
        <button role="radio" aria-checked={sporet?.slug === s.slug} class:valgt={sporet?.slug === s.slug} onclick={() => velg(s)} disabled={arbeider || opptatt} title={venter || `Legg forslaget i «${s.navn}»`}>{s.navn}</button>
      {/each}
    </div>
    <span class="luft"></span>
    <button class="knapp fare" onclick={slett} disabled={arbeider || opptatt} title={venter || 'Slett forslaget. Det legges i papirkurven.'} data-test="forslag-slett">Slett</button>
    <button class="knapp" onclick={behold} disabled={arbeider || opptatt || lager.lagrer} title={venter || 'Forslaget blir liggende som utkast, og stripen lukkes.'} data-test="forslag-behold">Behold som utkast</button>
    <button class="knapp primar" onclick={publiser} disabled={arbeider || opptatt || lager.lagrer || !!lager.wpFeil || !!kanIkke} title={venter || kanIkke || 'Se over og publiser forslaget'} data-test="forslag-publiser">Publiser …</button>
  </div>
</div>

{#if flyttTil}
  <Sporbytte hva="flytt" til={flyttTil} {meld} lukk={() => (flyttTil = null)} />
{/if}

<style>
  .forslag {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 14px 11px;
    background: var(--k15-bg);
    border-bottom: 1px solid var(--k15-beige);
    box-shadow: inset 4px 0 0 var(--k15-beige);
  }
  .om {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 12px;
  }
  .hva {
    flex: none;
    font-family: var(--k15-font-heading);
    font-size: 11px;
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: var(--k15-skifer);
  }
  .tekst {
    font-size: 13px;
    color: var(--k15-blaagraa-mork);
  }
  .valg {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .luft {
    flex: 1;
  }
</style>
