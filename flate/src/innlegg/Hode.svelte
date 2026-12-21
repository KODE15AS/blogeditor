<script lang="ts">
  // Feltene rundt innlegget, øverst på arket: fremhevet bilde, sporet
  // under «Aktuelt», og utdrag. Uten spor kan innlegget ikke lagres.
  // Andre kategorier ligger bak en knapp. Forfatteren er den som er
  // logget inn. Tittelen er første linje i editoren under.
  import { tick } from 'svelte'
  import Ikon from '../Ikon.svelte'
  import Bilderedigering from './Bilderedigering.svelte'
  import Bildevelger from './Bildevelger.svelte'
  import { lager } from './lager.svelte'
  import Sporbytte from './Sporbytte.svelte'
  import { erStandard, medSpor, SPOR, sporFor, type Spor } from './spor'
  import { hentMedia, nyKategori, type Media } from './wp'

  let { meld }: { meld: (melding: string, erFeil?: boolean) => void } = $props()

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

  /** Sporet innlegget skal flyttes til, når Sporbytte.svelte spør først. */
  let flytt = $state<Spor | null>(null)

  async function velgSpor(s: Spor) {
    if (sporet?.slug === s.slug) return
    const { tittel, blokker } = lager.innhold()
    if (sporet && (tittel || blokker.length)) {
      flytt = s
      return
    }
    try {
      lager.sett({ kategorier: await medSpor(lager.felter.kategorier, s) })
    } catch (e) {
      meld(`Fikk ikke lagt innlegget i «${s.navn}»: ${(e as Error).message}`, true)
    }
  }

  /** Kategoriene som ikke er spor. De brukes sjelden, og ligger bak «Andre kategorier». */
  const andre = $derived(lager.kategoriliste.filter((k) => !SPOR.some((s) => s.slug === k.slug)))
  const andreValgt = $derived(andre.filter((k) => lager.felter.kategorier.includes(k.id) && !erStandard(k)))
  let visAndre = $state(false)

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

  /** Feltet vokser med teksten. */
  function voks(el: HTMLTextAreaElement) {
    const maal = () => {
      el.style.height = 'auto'
      el.style.height = `${el.scrollHeight}px`
    }
    $effect(() => {
      lager.felter.utdrag
      maal()
    })
  }
</script>

<div class="hode" data-test="hode">
  <div class="fremhevet">
    {#if lager.felter.fremhevet}
      <button class="bilde" onclick={() => (velger = true)} title="Bytt det fremhevede bildet" data-test="fremhevet">
        <img src={lager.felter.fremhevet.url} alt={lager.felter.fremhevet.alt} />
      </button>
      <button class="ikon rediger" title="Rediger bildet: roter, speilvend og beskjær" aria-label="Rediger det fremhevede bildet" onclick={rediger} data-test="fremhevet-rediger"><Ikon navn="beskjaer" /></button>
      <button class="ikon fjern" title="Fjern det fremhevede bildet" aria-label="Fjern det fremhevede bildet" onclick={() => lager.sett({ fremhevet: null })} data-test="fremhevet-fjern"><Ikon navn="lukk" /></button>
    {:else}
      <button class="bilde tom" onclick={() => (velger = true)} title="Bildet som vises øverst i innlegget og i lister" data-test="fremhevet">
        <Ikon navn="bilde" />
        <span>Fremhevet bilde</span>
      </button>
    {/if}
  </div>
  <div class="felter">
    <div class="sporlinje" class:mangler={!sporet && !lager.wpFeil}>
      <span class="k15-kicker">{sporet || lager.wpFeil ? 'Spor' : 'Velg spor'}</span>
      <div class="segment" role="radiogroup" aria-label="Spor under Aktuelt" data-test="spor">
        {#each SPOR as s (s.slug)}
          <button role="radio" aria-checked={sporet?.slug === s.slug} class:valgt={sporet?.slug === s.slug} onclick={() => velgSpor(s)} disabled={!!lager.wpFeil} data-test="spor-valg">{s.navn}</button>
        {/each}
      </div>
      <button class="lenkeknapp" aria-expanded={visAndre} onclick={() => (visAndre = !visAndre)} data-test="andre-kategorier">
        Andre kategorier{andreValgt.length ? `: ${andreValgt.map((k) => k.navn).join(', ')}` : ''}
      </button>
    </div>
    {#if visAndre}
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
    {/if}
    <textarea
      class="utdrag"
      rows="1"
      placeholder="Utdrag: én til to setninger som vises i lister og i søk"
      value={lager.felter.utdrag}
      oninput={(e) => lager.sett({ utdrag: e.currentTarget.value })}
      use:voks
      data-test="utdrag"
    ></textarea>
  </div>
</div>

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
  .hode {
    max-width: var(--editor-bredde);
    margin: 0 auto 28px;
    display: flex;
    gap: 16px;
    align-items: stretch;
    font-family: var(--k15-font-body);
    font-size: 13px;
    padding-bottom: 20px;
    border-bottom: 1px solid var(--k15-linje);
  }
  .fremhevet {
    position: relative;
    flex: none;
    width: 150px;
  }
  .bilde {
    width: 100%;
    height: 100%;
    min-height: 92px;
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
    position: absolute;
    inset: 0;
    border-radius: 8px;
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
    top: 4px;
    right: 4px;
    height: 24px;
    min-width: 24px;
    padding: 0;
    background: var(--k15-hvit);
    border-color: var(--k15-linje);
  }
  .rediger {
    right: 32px;
  }
  .felter {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .sporlinje {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  /* To valg, ett av dem valgt: som modusknappen i web-profilen. */
  .segment {
    display: inline-flex;
    border: 0.8px solid var(--k15-blaagraa-mork);
    border-radius: var(--k15-radius-knapp);
    overflow: hidden;
  }
  .segment button {
    border: none;
    background: var(--k15-hvit);
    padding: 4px 14px;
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
  /* Uten spor kan innlegget ikke lagres (lager.hindrer). */
  .mangler .segment {
    border-color: var(--k15-signal-gul);
    box-shadow: 0 0 0 2px color-mix(in srgb, var(--k15-signal-gul) 30%, transparent);
  }
  .mangler .segment button + button {
    border-left-color: var(--k15-signal-gul);
  }
  .mangler .k15-kicker {
    color: var(--k15-signal-gul);
  }
  .lenkeknapp {
    border: none;
    background: none;
    padding: 2px 4px;
    font-size: 12px;
    color: var(--k15-noytralgraa);
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .kategorier {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .k15-kicker {
    font-family: var(--k15-font-heading);
    font-size: 11px;
    letter-spacing: 2px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    margin-right: 4px;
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
  .utdrag {
    flex: 1;
    width: 100%;
    min-height: 44px;
    resize: none;
    overflow: hidden;
    border: 1px solid transparent;
    border-radius: 8px;
    padding: 6px 8px;
    margin-left: -8px;
    background: none;
    color: var(--k15-blaagraa-mork);
    font-size: 14px;
    line-height: 1.5;
    outline: none;
  }
  .utdrag::placeholder {
    color: var(--k15-noytralgraa);
  }
  .utdrag:hover {
    border-color: var(--k15-linje);
  }
  .utdrag:focus {
    border-color: var(--k15-blaagraa-lys);
    background: var(--k15-hvit);
  }
</style>
