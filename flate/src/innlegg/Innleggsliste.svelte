<script lang="ts">
  // Innleggene: det som ikke er lagret i WordPress ennå, og det som
  // ligger der. Et klikk åpner innlegget i editoren. Fanene er «Alle» og
  // de to sporene under «Aktuelt» (spor.ts). Et nytt innlegg lages alltid
  // i et spor: i «Alle» står én knapp for hvert.
  import { onMount } from 'svelte'
  import { lager, type KopiIListe } from './lager.svelte'
  import { nyttISpor, SPOR, sporFor, type Spor } from './spor'
  import { innleggene, type IListe } from './wp'

  let { lukk, meld }: { lukk: () => void; meld: (melding: string, erFeil?: boolean) => void } = $props()

  let kopier = $state<KopiIListe[]>([])
  let liste = $state<IListe[] | null>(null)
  let feil = $state('')
  let sok = $state('')
  let aapner = $state('')
  let nr = 0

  const FANE = 'blogeditor-liste-fane'
  type Fane = 'alle' | Spor['slug']
  const lagret = localStorage.getItem(FANE)
  let fane = $state<Fane>(SPOR.some((s) => s.slug === lagret) ? (lagret as Fane) : 'alle')
  function velgFane(f: Fane) {
    fane = f
    localStorage.setItem(FANE, f)
  }

  const rader = $derived((liste ?? []).map((p) => ({ p, spor: sporFor(p.kategorier, lager.kategoriliste) })))
  const synlige = $derived(fane === 'alle' ? rader : rader.filter((x) => x.spor?.slug === fane))
  const antall = (f: Fane) => (f === 'alle' ? rader.length : rader.filter((x) => x.spor?.slug === f).length)
  const knapper = $derived(fane === 'alle' ? SPOR : SPOR.filter((s) => s.slug === fane))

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
    lukk()
    try {
      await nyttISpor(s)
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

    <div class="faner" role="tablist" aria-label="Spor under Aktuelt" data-test="liste-faner">
      {#each [{ slug: 'alle', navn: 'Alle' } as const, ...SPOR] as f (f.slug)}
        <button role="tab" class="fane" class:valgt={fane === f.slug} aria-selected={fane === f.slug} onclick={() => velgFane(f.slug)} data-test="liste-fane">
          {f.navn}{#if liste}<span class="antall">{antall(f.slug)}</span>{/if}
        </button>
      {/each}
    </div>

    <div class="ark" role="tabpanel" data-test="liste-ark">
      <div class="arktopp">
        {#each knapper as s (s.slug)}
          <button class="knapp primar liten" onclick={() => nytt(s)} disabled={!!lager.wpFeil} data-test="liste-nytt">{s.nytt}</button>
        {/each}
      </div>

      {#if fane === 'alle' && bareHer.length}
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
        <span class="k15-kicker">I WordPress</span>
      {/if}

      {#if liste === null && !feil}
        <p class="dempet tom">Henter innleggene …</p>
      {:else if liste && !synlige.length}
        <p class="dempet tom">{sok ? 'Ingen passer med søket.' : 'Ingen innlegg ennå.'}</p>
      {:else if liste}
        <ul>
          {#each synlige as { p, spor } (p.id)}
            <li>
              <button class="rad" class:denne={lager.felter.wpId === p.id} onclick={() => aapne(p)} disabled={!!aapner} data-test="liste-innlegg">
                <span class="tittel">{p.tittel || 'Uten tittel'}</span>
                {#if ulagredeWp.has(p.id)}<span class="merke gul">Ulagret</span>{/if}
                {#if fane === 'alle'}
                  {#if spor}
                    <span class="spor">{spor.navn}</span>
                  {:else}
                    <span class="merke gul" title="Vises ikke under Aktuelt. Åpne innlegget og velg spor.">Velg spor</span>
                  {/if}
                {/if}
                <span class="merke" class:publisert={p.status === 'publish'}>{STATUS[p.status] ?? p.status}</span>
                <span class="dempet">{aapner === `wp-${p.id}` ? 'Åpner …' : naar(Date.parse(`${p.endret}Z`))}</span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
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
  /* Fanene i samme form som på kode15.no/moterom og /aktuelt. */
  .faner {
    display: flex;
    gap: 4px;
    margin-top: 14px;
    border-bottom: 2px solid var(--k15-beige);
  }
  .fane {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-bottom: -2px;
    padding: 10px 22px 9px;
    border: 2px solid var(--k15-blaagraa-lys);
    border-bottom: none;
    border-radius: 18px 18px 0 0;
    background: var(--k15-blaagraa-lys);
    color: var(--k15-hvit);
    font-family: var(--k15-font-heading);
    font-size: 12px;
    letter-spacing: 1px;
    text-transform: uppercase;
    cursor: pointer;
  }
  .fane:hover:not(.valgt) {
    background: var(--k15-blaagraa-mork);
    border-color: var(--k15-blaagraa-mork);
  }
  .fane.valgt {
    background: var(--k15-hvit);
    color: var(--k15-skifer);
    border-color: var(--k15-beige);
    box-shadow: 0 2px 0 var(--k15-hvit);
  }
  .antall {
    font-family: var(--k15-font-body);
    font-size: 11px;
    letter-spacing: 0;
    opacity: 0.75;
  }
  .ark {
    border: 2px solid var(--k15-beige);
    border-top: none;
    border-radius: 0 0 12px 12px;
    padding: 12px 14px 14px;
  }
  .arktopp {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-bottom: 4px;
  }
  .spor {
    flex: none;
    font-size: 11px;
    color: var(--k15-noytralgraa);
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
