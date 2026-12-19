<script lang="ts">
  // Innleggene: det som ikke er lagret i WordPress ennå, og det som
  // ligger der. Et klikk åpner innlegget i editoren. De to sporene under
  // «Aktuelt» (spor.ts) står i hver sin kolonne, med hver sin knapp for et
  // nytt innlegg. Det som ikke har spor, står under.
  import { onMount } from 'svelte'
  import { lager, type KopiIListe } from './lager.svelte'
  import { medSpor, SPOR, sporFor, type Spor } from './spor'
  import { innleggene, type IListe } from './wp'

  let { lukk, meld }: { lukk: () => void; meld: (melding: string, erFeil?: boolean) => void } = $props()

  let kopier = $state<KopiIListe[]>([])
  let liste = $state<IListe[] | null>(null)
  let feil = $state('')
  let sok = $state('')
  let aapner = $state('')
  let nr = 0

  /** Innleggene i hvert spor, og de uten spor. */
  const grupper = $derived.by(() => {
    const ut = new Map<string, IListe[]>([...SPOR.map((s) => [s.slug, []] as [string, IListe[]]), ['uten', []]])
    for (const p of liste ?? []) ut.get(sporFor(p.kategorier, lager.kategoriliste)?.slug ?? 'uten')!.push(p)
    return ut
  })

  const STATUS: Record<string, string> = { draft: 'Utkast', publish: 'Publisert', future: 'Planlagt', pending: 'Venter', private: 'Privat', ny: 'Nytt' }

  async function hent() {
    const denne = ++nr
    try {
      const svar = await innleggene(sok.trim())
      if (denne === nr) {
        liste = svar
        feil = ''
      }
    } catch (e) {
      if (denne === nr) feil = (e as Error).message
    }
  }

  onMount(() => {
    hent()
    lager
      .kopier()
      .then((k) => (kopier = k.filter((x) => x.ulagret)))
      .catch(() => null)
  })

  let timer: ReturnType<typeof setTimeout> | null = null
  function sokEndret() {
    if (timer) clearTimeout(timer)
    timer = setTimeout(hent, 250)
  }

  function naar(ms: number): string {
    return new Date(ms).toLocaleString('nb-NO', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })
  }

  /** Innlegg i WordPress som har endringer hos Blogeditor som ikke er lagret der. */
  const ulagredeWp = $derived(new Set(kopier.filter((k) => k.wpId !== null).map((k) => k.wpId)))
  const bareHer = $derived(kopier.filter((k) => k.wpId === null))

  async function aapneKopi(k: KopiIListe) {
    aapner = k.nokkel
    try {
      await lager.aapneKopi(k.nokkel)
      lukk()
    } catch (e) {
      feil = (e as Error).message
    } finally {
      aapner = ''
    }
  }

  async function aapne(p: IListe) {
    aapner = `wp-${p.id}`
    try {
      const svar = await lager.aapneWp(p.id)
      if (svar.ukjent.length) {
        feil = `«${p.tittel || 'Uten tittel'}» kan ikke redigeres i Blogeditor: ${svar.ukjent.join('. ')}. Innlegget er ikke endret.`
        return
      }
      if (svar.kopi) meld('Innlegget har endringer som ikke er lagret i WordPress. De står i editoren.')
      lukk()
    } catch (e) {
      feil = (e as Error).message
    } finally {
      aapner = ''
    }
  }

  async function nytt(s: Spor) {
    lager.nytt()
    lukk()
    try {
      // Ikke en endring: et nytt innlegg ingen har skrevet i, lagres ikke.
      lager.felter = { ...lager.felter, kategorier: await medSpor([], s) }
    } catch (e) {
      meld(`Fikk ikke lagt innlegget i «${s.navn}»: ${(e as Error).message}`, true)
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (e.preventDefault(), lukk())} />

<div class="slor" role="presentation" onclick={(e) => e.target === e.currentTarget && lukk()}>
  <div class="dialog bred" role="dialog" aria-modal="true" aria-label="Innlegg" data-test="innleggsliste">
    <div class="topp">
      <h2>Innlegg</h2>
      <!-- svelte-ignore a11y_autofocus -->
      <input class="felt sok" type="search" placeholder="Søk" bind:value={sok} oninput={sokEndret} autofocus />
      <button class="knapp" onclick={lukk}>Lukk</button>
    </div>
    {#if feil}<p class="feil" data-test="liste-feil">{feil}</p>{/if}

    {#if bareHer.length}
      <span class="k15-kicker">Ikke lagret i WordPress ennå</span>
      <ul>
        {#each bareHer as k (k.nokkel)}
          <li>
            <button class="rad" class:denne={k.nokkel === lager.felter.nokkel} onclick={() => aapneKopi(k)} disabled={!!aapner} data-test="liste-kopi">
              <span class="tittel">{k.tittel || 'Uten tittel'}</span>
              <span class="merke gul">Bare her</span>
              <span class="dempet">{naar(k.endret)}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}

    {#snippet rad(p: IListe, merke: boolean)}
      <li>
        <button class="rad" class:denne={lager.felter.wpId === p.id} onclick={() => aapne(p)} disabled={!!aapner} data-test="liste-innlegg">
          <span class="tittel">{p.tittel || 'Uten tittel'}</span>
          {#if ulagredeWp.has(p.id)}<span class="merke gul">Ulagret</span>{/if}
          {#if merke}<span class="merke" class:publisert={p.status === 'publish'}>{STATUS[p.status] ?? p.status}</span>{/if}
          <span class="dempet">{aapner === `wp-${p.id}` ? 'Åpner …' : naar(Date.parse(`${p.endret}Z`))}</span>
        </button>
      </li>
    {/snippet}

    {#if liste === null && !feil}
      <p class="dempet">Henter innleggene …</p>
    {:else if liste}
      <div class="kolonner">
        {#each SPOR as s (s.slug)}
          {@const innl = grupper.get(s.slug) ?? []}
          <section class="kolonne" data-test="liste-spor">
            <div class="kolonnetopp">
              <span class="k15-kicker">{s.navn}</span>
              <button class="knapp primar liten" onclick={() => nytt(s)} disabled={!!lager.wpFeil} data-test="liste-nytt">{s.nytt}</button>
            </div>
            {#if innl.length}
              <ul>
                {#each innl as p (p.id)}{@render rad(p, true)}{/each}
              </ul>
            {:else}
              <p class="dempet tom">{sok ? 'Ingen passer med søket.' : 'Ingen innlegg ennå.'}</p>
            {/if}
          </section>
        {/each}
      </div>
      {#if grupper.get('uten')?.length}
        <span class="k15-kicker">Uten spor: vises ikke under Aktuelt</span>
        <ul>
          {#each grupper.get('uten') ?? [] as p (p.id)}{@render rad(p, true)}{/each}
        </ul>
      {/if}
    {/if}
  </div>
</div>

<style>
  .topp {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 8px;
  }
  .topp h2 {
    margin: 0;
    font-size: 18px;
  }
  .sok {
    flex: 1;
    min-width: 0;
  }
  .kolonner {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 24px;
  }
  .kolonnetopp {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    border-bottom: 2px solid var(--k15-beige);
    padding-bottom: 6px;
    margin-top: 14px;
  }
  .kolonnetopp .k15-kicker {
    margin: 0;
    color: var(--k15-skifer);
  }
  .knapp.liten {
    padding: 4px 12px;
    font-size: 11px;
  }
  .tom {
    padding: 10px;
    text-align: left;
  }
  .k15-kicker {
    display: block;
    font-family: var(--k15-font-heading);
    font-size: 11px;
    letter-spacing: 2px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    margin: 18px 0 6px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 52vh;
    overflow: auto;
  }
  .rad {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 10px;
    border: none;
    border-bottom: 1px solid var(--k15-linje);
    background: none;
    text-align: left;
    cursor: pointer;
  }
  .rad:hover:not(:disabled) {
    background: var(--k15-flate);
  }
  .rad.denne {
    box-shadow: inset 3px 0 0 var(--k15-beige);
  }
  .tittel {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--k15-skifer);
  }
  .merke {
    flex: none;
    border: 0.8px solid var(--k15-linje);
    border-radius: var(--k15-radius-knapp);
    padding: 0 9px;
    font-size: 11px;
    color: var(--k15-blaagraa-mork);
  }
  .merke.publisert {
    border-color: var(--k15-signal-gronn);
    color: var(--k15-signal-gronn);
  }
  .merke.gul {
    border-color: var(--k15-signal-gul);
    color: var(--k15-signal-gul);
  }
  .dempet {
    flex: none;
    min-width: 96px;
    text-align: right;
  }
  p {
    margin: 6px 0;
  }
</style>
