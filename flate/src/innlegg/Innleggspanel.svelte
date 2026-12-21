<script lang="ts">
  // Feltene rundt innlegget, som ikke er en del av det leseren ser i
  // innlegget: sporet under «Aktuelt», det fremhevede bildet, utdraget og
  // andre kategorier. De brukes én gang per innlegg, og ligger derfor i et
  // panel, så arket er innlegget slik det blir på nettstedet. Uten spor
  // kan innlegget ikke lagres. Forfatteren er den som er logget inn.
  import { tick } from 'svelte'
  import Ikon from '../Ikon.svelte'
  import Bilderedigering from './Bilderedigering.svelte'
  import Bildevelger from './Bildevelger.svelte'
  import { lager } from './lager.svelte'
  import Sporbytte from './Sporbytte.svelte'
  import { erStandard, medSpor, SPOR, sporFor, type Spor } from './spor'
  import { hentMedia, nyKategori, type Media } from './wp'

  let { lukk, meld }: { lukk: () => void; meld: (melding: string, erFeil?: boolean) => void } = $props()

  let velger = $state(false)
  let nyttNavn = $state<string | null>(null)
  let nyttFelt = $state<HTMLInputElement | null>(null)

  function velgFremhevet(m: Media) {
    velger = false
    redigeres = null
    lager.sett({ fremhevet: { id: m.id, url: (m.storrelser.large ?? m).url, alt: m.alt } })
  }

  /** Det fremhevede bildet er åpent i Bilderedigering.svelte. */
  let redigeres = $state<Media | null>(null)

  async function rediger() {
    const f = lager.felter.fremhevet
    if (!f) return
    try {
      redigeres = await hentMedia(f.id)
    } catch (e) {
      meld((e as Error).message, true)
    }
  }

  const sporet = $derived(sporFor(lager.felter.kategorier, lager.kategoriliste))
  const andreSpor = $derived(SPOR.find((s) => s.slug !== sporet?.slug) ?? SPOR[0])

  /** Sporet innlegget skal flyttes til. Sporbytte.svelte spør først. */
  let flytt = $state<Spor | null>(null)

  async function velgSpor(s: Spor) {
    if (sporet) {
      flytt = s
      return
    }
    try {
      lager.sett({ kategorier: await medSpor(lager.felter.kategorier, s) })
    } catch (e) {
      meld(`Fikk ikke lagt innlegget i «${s.navn}»: ${(e as Error).message}`, true)
    }
  }

  const andre = $derived(lager.kategoriliste.filter((k) => !SPOR.some((s) => s.slug === k.slug) && !erStandard(k)))

  function bytt(id: number) {
    const k = lager.felter.kategorier
    lager.sett({ kategorier: k.includes(id) ? k.filter((x) => x !== id) : [...k, id] })
  }

  async function lagKategori() {
    const navn = (nyttNavn ?? '').trim()
    nyttNavn = null
    if (!navn) return
    const finnes = lager.kategoriliste.find((k) => k.navn.toLowerCase() === navn.toLowerCase())
    if (finnes) {
      if (!lager.felter.kategorier.includes(finnes.id)) bytt(finnes.id)
      return
    }
    try {
      const k = await nyKategori(navn)
      lager.kategoriliste = [...lager.kategoriliste, k].sort((a, b) => a.navn.localeCompare(b.navn, 'nb'))
      bytt(k.id)
    } catch (e) {
      meld((e as Error).message, true)
    }
  }
</script>

<aside class="panel" data-test="innleggspanel">
  <div class="topp">
    <h3>Bilde, utdrag og spor</h3>
    <button class="ikon" title="Lukk" aria-label="Lukk" onclick={lukk}><Ikon navn="lukk" /></button>
  </div>

  <span class="gruppe">Spor</span>
  {#if sporet}
    <div class="sporlinje" data-test="spor">
      <strong>{sporet.navn}</strong>
      <button class="lenkeknapp" onclick={() => velgSpor(andreSpor)} disabled={!!lager.wpFeil} data-test="spor-flytt">Flytt til «{andreSpor.navn}» …</button>
    </div>
  {:else}
    <p class="mangler">Velg spor. Uten spor kan innlegget ikke lagres.</p>
    <div class="sporlinje" data-test="spor">
      {#each SPOR as s (s.slug)}
        <button class="merke" onclick={() => velgSpor(s)} disabled={!!lager.wpFeil} data-test="spor-valg">{s.navn}</button>
      {/each}
    </div>
  {/if}

  <span class="gruppe">Fremhevet bilde</span>
  <div class="fremhevet">
    {#if lager.felter.fremhevet}
      <button class="bilde" onclick={() => (velger = true)} title="Bytt det fremhevede bildet" data-test="fremhevet">
        <img src={lager.felter.fremhevet.url} alt={lager.felter.fremhevet.alt} />
      </button>
      <button class="ikon rediger" title="Rediger bildet: roter, speilvend og beskjær" aria-label="Rediger det fremhevede bildet" onclick={rediger} data-test="fremhevet-rediger"><Ikon navn="beskjaer" /></button>
      <button class="ikon fjern" title="Fjern det fremhevede bildet" aria-label="Fjern det fremhevede bildet" onclick={() => lager.sett({ fremhevet: null })} data-test="fremhevet-fjern"><Ikon navn="lukk" /></button>
    {:else}
      <button class="bilde tom" onclick={() => (velger = true)} title="Bildet som vises i lister og når innlegget deles" data-test="fremhevet">
        <Ikon navn="bilde" />
        <span>Velg bilde</span>
      </button>
    {/if}
  </div>

  <label class="gruppe" for="utdrag">Utdrag</label>
  <textarea
    id="utdrag"
    class="utdrag"
    rows="4"
    placeholder="Én til to setninger som vises i lister og i søk"
    value={lager.felter.utdrag}
    oninput={(e) => lager.sett({ utdrag: e.currentTarget.value })}
    data-test="utdrag"
  ></textarea>

  <span class="gruppe">Andre kategorier</span>
  <div class="kategorier" data-test="kategorier">
    {#each andre as k (k.id)}
      <button class="merke" class:valgt={lager.felter.kategorier.includes(k.id)} aria-pressed={lager.felter.kategorier.includes(k.id)} onclick={() => bytt(k.id)} data-test="kategori">{k.navn}</button>
    {/each}
    {#if nyttNavn !== null}
      <input
        class="ny"
        bind:this={nyttFelt}
        bind:value={nyttNavn}
        placeholder="Navn på kategorien"
        onkeydown={(e) => (e.key === 'Enter' ? (e.preventDefault(), lagKategori()) : e.key === 'Escape' ? (nyttNavn = null) : null)}
        onblur={lagKategori}
        data-test="kategori-navn"
      />
    {:else if !lager.wpFeil}
      <button
        class="merke ny-knapp"
        title="Ny kategori"
        onclick={async () => {
          nyttNavn = ''
          await tick()
          nyttFelt?.focus()
        }}
        data-test="kategori-ny">+ Ny</button
      >
    {/if}
  </div>
</aside>

{#if velger}
  <Bildevelger tittel="Fremhevet bilde" velg={velgFremhevet} lukk={() => (velger = false)} />
{/if}
{#if flytt}
  <Sporbytte hva="flytt" til={flytt} {meld} lukk={() => (flytt = null)} />
{/if}
{#if redigeres}
  <Bilderedigering media={redigeres} ferdig={velgFremhevet} lukk={() => (redigeres = null)} />
{/if}

<style>
  .panel {
    position: absolute;
    top: 10px;
    right: 14px;
    z-index: 12;
    width: 320px;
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
  .gruppe {
    display: block;
    font-family: var(--k15-font-heading);
    font-size: 10px;
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    margin: 18px 0 6px;
  }
  .sporlinje {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .sporlinje strong {
    font-weight: 500;
    color: var(--k15-skifer);
  }
  .mangler {
    margin: 0 0 6px;
    color: var(--k15-signal-gul);
  }
  .lenkeknapp {
    border: none;
    background: none;
    padding: 2px 0;
    font-size: 12px;
    color: var(--k15-noytralgraa);
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .fremhevet {
    position: relative;
  }
  .bilde {
    width: 100%;
    aspect-ratio: 16 / 9;
    padding: 0;
    border: 1px solid var(--k15-linje);
    border-radius: 8px;
    background: var(--k15-flate);
    overflow: hidden;
    cursor: pointer;
    display: block;
  }
  .bilde img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .bilde.tom {
    border-style: dashed;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    color: var(--k15-blaagraa-lys);
    font-size: 12px;
  }
  .bilde:hover {
    border-color: var(--k15-blaagraa-lys);
  }
  .fjern,
  .rediger {
    position: absolute;
    top: 6px;
    right: 6px;
    height: 24px;
    min-width: 24px;
    padding: 0;
    background: var(--k15-hvit);
    border-color: var(--k15-linje);
  }
  .rediger {
    right: 34px;
  }
  .utdrag {
    width: 100%;
    box-sizing: border-box;
    resize: vertical;
    border: 1px solid var(--k15-linje);
    border-radius: 8px;
    padding: 6px 8px;
    color: var(--k15-blaagraa-mork);
    font-family: var(--k15-font-body);
    font-size: 13px;
    line-height: 1.5;
    outline: none;
  }
  .utdrag:focus {
    border-color: var(--k15-blaagraa-lys);
  }
  .kategorier {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .merke {
    border: 0.8px solid var(--k15-linje);
    border-radius: var(--k15-radius-knapp);
    background: var(--k15-hvit);
    color: var(--k15-blaagraa-mork);
    padding: 2px 11px;
    font-size: 12px;
    cursor: pointer;
  }
  .merke:hover {
    border-color: var(--k15-blaagraa-lys);
  }
  .merke.valgt {
    background: var(--k15-blaagraa-mork);
    border-color: var(--k15-blaagraa-mork);
    color: var(--k15-hvit);
  }
  .merke.ny-knapp {
    border-style: dashed;
    color: var(--k15-blaagraa-lys);
  }
  .ny {
    border: 1px solid var(--k15-linje);
    border-radius: var(--k15-radius-knapp);
    padding: 2px 11px;
    font-size: 12px;
    width: 160px;
    outline: none;
  }
</style>
