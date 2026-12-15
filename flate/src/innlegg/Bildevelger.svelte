<script lang="ts">
  // Velg et bilde: last opp et nytt, eller ta et som ligger i
  // mediebiblioteket i WordPress.
  import { onMount } from 'svelte'
  import { lastOppBilde, mediebibliotek, type Media } from './wp'

  let { tittel, velg, lukk }: { tittel: string; velg: (m: Media) => void; lukk: () => void } = $props()

  let bilder = $state<Media[] | null>(null)
  let feil = $state('')
  let sok = $state('')
  let lasterOpp = $state(false)
  let filvelger = $state<HTMLInputElement | null>(null)
  let nr = 0

  async function hent() {
    const denne = ++nr
    try {
      const liste = await mediebibliotek(sok.trim())
      if (denne === nr) bilder = liste
    } catch (e) {
      if (denne === nr) feil = (e as Error).message
    }
  }

  onMount(hent)

  let timer: ReturnType<typeof setTimeout> | null = null
  function sokEndret() {
    if (timer) clearTimeout(timer)
    timer = setTimeout(hent, 250)
  }

  async function lastOpp(e: Event & { currentTarget: HTMLInputElement }) {
    const fil = e.currentTarget.files?.[0]
    e.currentTarget.value = ''
    if (!fil) return
    lasterOpp = true
    feil = ''
    try {
      velg(await lastOppBilde(fil))
    } catch (err) {
      feil = (err as Error).message
    } finally {
      lasterOpp = false
    }
  }

  const lite = (m: Media) => (m.storrelser.medium ?? m.storrelser.thumbnail ?? m).url
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (e.preventDefault(), lukk())} />

<div class="slor" role="presentation" onclick={(e) => e.target === e.currentTarget && lukk()}>
  <div class="dialog bred" role="dialog" aria-modal="true" aria-label={tittel} data-test="bildevelger">
    <div class="topp">
      <h2>{tittel}</h2>
      <input class="felt sok" type="search" placeholder="Søk i mediebiblioteket" bind:value={sok} oninput={sokEndret} />
      <button class="knapp primar" onclick={() => filvelger?.click()} disabled={lasterOpp} data-test="velger-last-opp">{lasterOpp ? 'Laster opp …' : 'Last opp nytt'}</button>
      <button class="knapp" onclick={lukk}>Lukk</button>
    </div>
    {#if feil}<p class="feil">{feil}</p>{/if}
    {#if bilder === null && !feil}
      <p class="dempet">Henter bildene …</p>
    {:else if bilder && !bilder.length}
      <p class="dempet">{sok ? 'Ingen bilder passer med søket.' : 'Mediebiblioteket er tomt. Last opp et bilde.'}</p>
    {:else if bilder}
      <div class="rutenett">
        {#each bilder as m (m.id)}
          <button class="bilde" onclick={() => velg(m)} title={m.alt || 'Uten alt-tekst'} data-test="velger-bilde">
            <img src={lite(m)} alt={m.alt} loading="lazy" />
          </button>
        {/each}
      </div>
    {/if}
  </div>
</div>

<input bind:this={filvelger} class="skjult" type="file" accept="image/jpeg,image/png,image/gif,image/webp,image/avif" onchange={lastOpp} tabindex="-1" aria-hidden="true" />

<style>
  .topp {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 14px;
  }
  .topp h2 {
    margin: 0;
    font-size: 18px;
    flex: none;
  }
  .sok {
    flex: 1;
    min-width: 0;
  }
  .rutenett {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 10px;
    max-height: 62vh;
    overflow: auto;
    padding: 2px;
  }
  .bilde {
    padding: 0;
    border: 1px solid var(--k15-linje);
    border-radius: 8px;
    background: var(--k15-flate);
    overflow: hidden;
    cursor: pointer;
    aspect-ratio: 4 / 3;
  }
  .bilde:hover,
  .bilde:focus-visible {
    outline: 2px solid var(--k15-beige);
    outline-offset: 1px;
  }
  .bilde img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .skjult {
    display: none;
  }
</style>
