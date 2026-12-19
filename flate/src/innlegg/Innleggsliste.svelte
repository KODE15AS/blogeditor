<script lang="ts">
  // Innleggene: det som ikke er lagret i WordPress ennå, og det som
  // ligger der. Et klikk åpner innlegget i editoren. Fanene skiller de to
  // sporene under «Aktuelt» (spor.ts), og et nytt innlegg havner i sporet
  // som er valgt.
  import { onMount } from 'svelte'
  import { lager, type KopiIListe } from './lager.svelte'
  import { kategoriFor, SPOR, sporFor } from './spor'
  import { innleggene, type IListe } from './wp'

  let { lukk, meld }: { lukk: () => void; meld: (melding: string, erFeil?: boolean) => void } = $props()

  let kopier = $state<KopiIListe[]>([])
  let liste = $state<IListe[] | null>(null)
  let feil = $state('')
  let sok = $state('')
  let aapner = $state('')
  let nr = 0

  const FANE = 'blogeditor-innlegg-fane'
  const FANER = [{ id: 'alle', navn: 'Alle' }, ...SPOR.map((s) => ({ id: s.slug, navn: s.navn })), { id: 'uten', navn: 'Uten spor' }]
  let fane = $state(FANER.some((f) => f.id === localStorage.getItem(FANE)) ? localStorage.getItem(FANE)! : 'alle')
  const sporet = $derived(SPOR.find((s) => s.slug === fane) ?? null)

  function velgFane(id: string) {
    fane = id
    localStorage.setItem(FANE, id)
    liste = null
    hent()
  }

  const STATUS: Record<string, string> = { draft: 'Utkast', publish: 'Publisert', future: 'Planlagt', pending: 'Venter', private: 'Privat', ny: 'Nytt' }

  async function hent() {
    const denne = ++nr
    const sporene = SPOR.map((s) => lager.kategoriliste.find((k) => k.slug === s.slug)?.id).filter((id): id is number => !!id)
    const i = sporet ? lager.kategoriliste.find((k) => k.slug === sporet.slug)?.id : undefined
    if (sporet && !i) {
      // Kategorien er ikke laget ennå, så ingen innlegg er i sporet.
      liste = []
      return
    }
    try {
      const svar = await innleggene(sok.trim(), fane === 'uten' ? { utenom: sporene } : { i })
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

  async function nytt() {
    const s = sporet
    lager.nytt()
    lukk()
    if (!s) return
    try {
      const k = await kategoriFor(s)
      // Ikke en endring: et nytt innlegg ingen har skrevet i, lagres ikke.
      lager.felter = { ...lager.felter, kategorier: [k.id] }
    } catch (e) {
      meld(`Fikk ikke lagt innlegget i «${s.navn}»: ${(e as Error).message}`, true)
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (e.preventDefault(), lukk())} />

<div class="slor" role="presentation" onclick={(e) => e.target === e.currentTarget && lukk()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-label="Innlegg" data-test="innleggsliste">
    <div class="topp">
      <h2>Innlegg</h2>
      <!-- svelte-ignore a11y_autofocus -->
      <input class="felt sok" type="search" placeholder="Søk" bind:value={sok} oninput={sokEndret} autofocus />
      <button class="knapp primar" onclick={nytt} data-test="liste-nytt">{sporet?.nytt ?? 'Nytt innlegg'}</button>
      <button class="knapp" onclick={lukk}>Lukk</button>
    </div>
    <div class="faner" role="tablist" aria-label="Spor">
      {#each FANER as f (f.id)}
        <button class="fane" class:valgt={fane === f.id} role="tab" aria-selected={fane === f.id} onclick={() => velgFane(f.id)} data-test="liste-fane">{f.navn}</button>
      {/each}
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

    <span class="k15-kicker">{lager.wpFeil ? 'WordPress' : 'I WordPress'}</span>
    {#if liste === null && !feil}
      <p class="dempet">Henter innleggene …</p>
    {:else if liste && !liste.length}
      <p class="dempet">{sok ? 'Ingen innlegg passer med søket.' : sporet ? `Det finnes ingen innlegg i «${sporet.navn}» ennå.` : 'Det finnes ingen innlegg ennå.'}</p>
    {:else if liste}
      <ul>
        {#each liste as p (p.id)}
          {@const s = fane === 'alle' ? sporFor(p.kategorier, lager.kategoriliste) : null}
          <li>
            <button class="rad" class:denne={lager.felter.wpId === p.id} onclick={() => aapne(p)} disabled={!!aapner} data-test="liste-innlegg">
              <span class="tittel">{p.tittel || 'Uten tittel'}</span>
              {#if s}<span class="merke spor" data-test="liste-spor">{s.navn}</span>{/if}
              {#if ulagredeWp.has(p.id)}<span class="merke gul">Ulagret</span>{/if}
              <span class="merke" class:publisert={p.status === 'publish'}>{STATUS[p.status] ?? p.status}</span>
              <span class="dempet">{aapner === `wp-${p.id}` ? 'Åpner …' : naar(Date.parse(`${p.endret}Z`))}</span>
            </button>
          </li>
        {/each}
      </ul>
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
  .faner {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid var(--k15-linje);
    margin-top: 6px;
  }
  .fane {
    border: none;
    background: none;
    padding: 8px 12px;
    margin-bottom: -1px;
    border-bottom: 2px solid transparent;
    font-family: var(--k15-font-heading);
    font-size: 12px;
    letter-spacing: 0.4px;
    color: var(--k15-noytralgraa);
    cursor: pointer;
  }
  .fane.valgt {
    color: var(--k15-skifer);
    border-bottom-color: var(--k15-beige);
  }
  .merke.spor {
    border-color: var(--k15-beige);
    color: var(--k15-skifer);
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
