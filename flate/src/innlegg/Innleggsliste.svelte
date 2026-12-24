<script lang="ts">
  // Innleggene, i én fane for hvert av de to sporene under «Aktuelt»
  // (spor.ts). Et klikk på et innlegg viser valgene for det under raden:
  // åpne det, flytte det til det andre sporet, avpublisere det, slette det,
  // eller lage et nytt innlegg fra det. Bytter sporet, kan agenten Tekst
  // skrive teksten om. Et dobbeltklikk åpner innlegget med en gang. Et nytt
  // innlegg lages alltid i sporet fanen viser.
  //
  // Å slette er å legge innlegget i papirkurven (sletting.ts). Den står
  // øverst i arket, og derfra hentes et innlegg tilbake som utkast.
  import { onMount } from 'svelte'
  import type { Meld } from '../api'
  import { lager, type KopiIListe } from './lager.svelte'
  import { nyttISpor, SPOR, sporFor, tidsbytte, tilSpor, type Spor } from './spor'
  import { advarsel, slettInnlegg, slettKopi, tilbake } from './sletting'
  import { avpubliser, innleggene, PAPIRKURV_DAGER, papirkurven, type IListe } from './wp'

  let { lukk, meld }: { lukk: () => void; meld: Meld } = $props()

  let kopier = $state<KopiIListe[]>([])
  let liste = $state<IListe[] | null>(null)
  /** Innleggene i papirkurven. */
  let kurv = $state<IListe[]>([])
  let visKurv = $state(false)
  let feil = $state('')
  let sok = $state('')
  let aapner = $state('')
  let nr = 0

  const FANE = 'blogeditor-liste-fane'
  const lagret = SPOR.find((s) => s.slug === localStorage.getItem(FANE))
  const aapent = sporFor(lager.felter.kategorier, lager.kategoriliste)
  let fane = $state<Spor>(aapent ?? lagret ?? SPOR[0])
  function velgFane(s: Spor) {
    fane = s
    utvidet = null
    slettKopien = ''
    localStorage.setItem(FANE, s.slug)
  }

  /** Innlegget som viser valgene sine under raden. */
  let utvidet = $state<number | null>(null)
  let skrivOm = $state(true)
  /** Spørsmålet som står under valgene: avpublisere eller slette. */
  let bekreft = $state<'' | 'avpubliser' | 'slett'>('')
  /** Innlegget som bare finnes her, og som spørres slettet. */
  let slettKopien = $state('')

  function utvid(p: IListe) {
    utvidet = utvidet === p.id ? null : p.id
    bekreft = ''
    slettKopien = ''
    skrivOm = true
  }

  const rader = $derived((liste ?? []).map((p) => ({ p, spor: sporFor(p.kategorier, lager.kategoriliste) })))
  // Et innlegg uten spor vises ikke under «Aktuelt»: det står i begge fanene til det får et.
  const synlige = $derived(rader.filter((x) => !x.spor || x.spor.slug === fane.slug))
  const antall = (s: Spor) => rader.filter((x) => x.spor?.slug === s.slug).length
  /** Papirkurven viser alt som er slettet, uansett spor: der leter en etter tittelen. */
  const iKurven = $derived(kurv.filter((p) => !sok.trim() || p.tittel.toLowerCase().includes(sok.trim().toLowerCase())))
  const annet = (s: Spor) => SPOR.find((x) => x.slug !== s.slug) ?? SPOR[0]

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

  function hentKopier() {
    lager
      .kopier()
      .then((k) => (kopier = k.filter((x) => x.ulagret)))
      .catch(() => null)
  }

  function hentKurv() {
    papirkurven()
      .then((k) => {
        kurv = k
        if (!k.length) visKurv = false
      })
      .catch(() => null)
  }

  /** Noe er slettet eller hentet tilbake: alt leses på nytt. */
  function oppdater() {
    hent()
    hentKopier()
    hentKurv()
  }

  onMount(oppdater)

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
  const bareHer = $derived(
    kopier.filter((k) => {
      const s = sporFor(k.kategorier ?? [], lager.kategoriliste)
      return k.wpId === null && (!s || s.slug === fane.slug)
    }),
  )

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

  /** Åpner innlegget i editoren, om det ikke er åpent alt. Usant når det ikke gikk. */
  async function aapne(p: IListe): Promise<boolean> {
    if (lager.felter.wpId === p.id) return true
    aapner = `wp-${p.id}`
    try {
      const svar = await lager.aapneWp(p.id)
      if (svar.ukjent.length) {
        feil = `«${p.tittel || 'Uten tittel'}» kan ikke redigeres i Blogeditor: ${svar.ukjent.join('. ')}. Innlegget er ikke endret.`
        return false
      }
      if (svar.kopi) meld('Innlegget har endringer som ikke er lagret i WordPress. De står i editoren.')
      return true
    } catch (e) {
      feil = (e as Error).message
      return false
    } finally {
      aapner = ''
    }
  }

  async function rediger(p: IListe) {
    if (await aapne(p)) lukk()
  }

  /** Flytter innlegget, eller lager et nytt fra det, i sporet `til`. */
  async function tilAnnet(p: IListe, hva: 'flytt' | 'forgren', til: Spor) {
    if (!(await aapne(p))) return
    aapner = `wp-${p.id}`
    try {
      const svar = await tilSpor(hva, til, skrivOm)
      meld(svar.melding, svar.feil)
      lukk()
    } catch (e) {
      feil = (e as Error).message
    } finally {
      aapner = ''
    }
  }

  async function tilUtkast(p: IListe) {
    aapner = `wp-${p.id}`
    try {
      const ny = await avpubliser(p.id)
      await lager.statusEndret(ny)
      p.status = ny.status
      p.endret = ny.endret
      bekreft = ''
      meld(`«${p.tittel || 'Uten tittel'}» er avpublisert. Det er et utkast nå, og vises ikke på nettstedet.`)
    } catch (e) {
      feil = (e as Error).message
    } finally {
      aapner = ''
    }
  }

  async function slett(p: IListe) {
    aapner = `wp-${p.id}`
    try {
      await slettInnlegg({ id: p.id, status: p.status, tittel: p.tittel }, meld, oppdater)
      liste = (liste ?? []).filter((x) => x.id !== p.id)
      utvidet = null
      bekreft = ''
    } catch (e) {
      feil = (e as Error).message
    } finally {
      aapner = ''
    }
  }

  async function slettBareHer(k: KopiIListe) {
    aapner = k.nokkel
    try {
      await slettKopi(k.nokkel, k.tittel, meld, oppdater)
      kopier = kopier.filter((x) => x.nokkel !== k.nokkel)
      slettKopien = ''
    } catch (e) {
      feil = (e as Error).message
    } finally {
      aapner = ''
    }
  }

  async function hentFraKurven(p: IListe) {
    aapner = `wp-${p.id}`
    await tilbake(p, 'draft', meld, oppdater)
    kurv = kurv.filter((x) => x.id !== p.id)
    if (!kurv.length) visKurv = false
    aapner = ''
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
      {#each SPOR as s (s.slug)}
        <button role="tab" class="fane" class:valgt={fane.slug === s.slug} aria-selected={fane.slug === s.slug} onclick={() => velgFane(s)} data-test="liste-fane">
          {s.navn}{#if liste}<span class="antall">{antall(s)}</span>{/if}
        </button>
      {/each}
    </div>

    <div class="ark" role="tabpanel" data-test="liste-ark">
      <div class="arktopp">
        {#if kurv.length}
          <button class="knapp liten" class:aktiv={visKurv} onclick={() => ((visKurv = !visKurv), (utvidet = null))} aria-pressed={visKurv} title="Innleggene som er slettet. De kan hentes tilbake." data-test="liste-papirkurv">Papirkurv<span class="antall">{kurv.length}</span></button>
        {/if}
        <span class="luft"></span>
        <button class="knapp primar liten" onclick={() => nytt(fane)} disabled={!!lager.wpFeil} data-test="liste-nytt">{fane.nytt}</button>
      </div>

      {#if visKurv}
        <p class="dempet tom">Det som er slettet, fra begge sporene. WordPress sletter det for godt etter {PAPIRKURV_DAGER} dager. Et innlegg du henter tilbake, blir et utkast.</p>
        <ul data-test="papirkurv">
          {#each iKurven as p (p.id)}
            <li class="medknapp">
              <span class="rad stille">
                <span class="tittel">{p.tittel || 'Uten tittel'}</span>
                <span class="merke">Slettet</span>
                <span class="dempet">{aapner === `wp-${p.id}` ? 'Et øyeblikk …' : naar(Date.parse(`${p.endret}Z`))}</span>
              </span>
              <button class="knapp liten" onclick={() => hentFraKurven(p)} disabled={!!aapner} data-test="papirkurv-hent">Hent tilbake</button>
            </li>
          {:else}
            <li><p class="dempet tom">Ingen passer med søket.</p></li>
          {/each}
        </ul>
      {:else}
        <ul>
          {#each bareHer as k (k.nokkel)}
            <li class:utvidet={slettKopien === k.nokkel}>
              <div class="medknapp">
                <button class="rad" class:denne={k.nokkel === lager.felter.nokkel} onclick={() => aapneKopi(k)} disabled={!!aapner} data-test="liste-kopi">
                  <span class="tittel">{k.tittel || 'Uten tittel'}</span>
                  <span class="merke gul" title="Ikke lagret i WordPress ennå">Bare her</span>
                  <span class="dempet">{naar(k.endret)}</span>
                </button>
                <button class="knapp liten fare" onclick={() => ((slettKopien = k.nokkel), (utvidet = null))} disabled={!!aapner || slettKopien === k.nokkel} data-test="kopi-slett">Slett</button>
              </div>
              {#if slettKopien === k.nokkel}
                <div class="valg">
                  <div class="bekreft fare" role="alert" data-test="kopi-bekreft">
                    <span>{advarsel('ny', false).join(' ')}</span>
                    <button class="knapp liten" onclick={() => (slettKopien = '')} disabled={!!aapner}>Avbryt</button>
                    <button class="knapp liten fare fylt" onclick={() => slettBareHer(k)} disabled={!!aapner} data-test="kopi-slett-ok">Slett</button>
                  </div>
                </div>
              {/if}
            </li>
          {/each}
        </ul>

        {#if liste === null && !feil}
          <p class="dempet tom">Henter innleggene …</p>
        {:else if liste && !synlige.length && !bareHer.length}
          <p class="dempet tom">{sok ? 'Ingen passer med søket.' : `Ingen innlegg i «${fane.navn}» ennå.`}</p>
        {:else if liste}
          <ul>
            {#each synlige as { p, spor } (p.id)}
              {@const til = spor ? annet(spor) : null}
              <li class:utvidet={utvidet === p.id}>
                <button class="rad" class:denne={lager.felter.wpId === p.id} aria-expanded={utvidet === p.id} onclick={() => utvid(p)} ondblclick={() => rediger(p)} disabled={!!aapner} data-test="liste-innlegg">
                  <span class="tittel">{p.tittel || 'Uten tittel'}</span>
                  {#if ulagredeWp.has(p.id)}<span class="merke gul">Ulagret</span>{/if}
                  {#if !spor}<span class="merke gul" title="Vises ikke under Aktuelt">Uten spor</span>{/if}
                  <span class="merke" class:publisert={p.status === 'publish'}>{STATUS[p.status] ?? p.status}</span>
                  <span class="dempet">{aapner === `wp-${p.id}` ? 'Et øyeblikk …' : naar(Date.parse(`${p.endret}Z`))}</span>
                </button>
                {#if utvidet === p.id}
                  <div class="valg" data-test="liste-valg">
                    <div class="linje">
                      <span class="k15-kicker">Rediger</span>
                      <button class="knapp primar liten" onclick={() => rediger(p)} disabled={!!aapner} data-test="valg-aapne">Åpne</button>
                      {#if til}
                        <button class="knapp liten" onclick={() => tilAnnet(p, 'flytt', til)} disabled={!!aapner} data-test="valg-flytt">Flytt til «{til.navn}»</button>
                      {:else}
                        {#each SPOR as s (s.slug)}
                          <button class="knapp liten" onclick={() => tilAnnet(p, 'flytt', s)} disabled={!!aapner} data-test="valg-flytt">Legg i «{s.navn}»</button>
                        {/each}
                      {/if}
                      {#if p.status === 'publish'}
                        <button class="knapp liten" onclick={() => (bekreft = 'avpubliser')} disabled={!!aapner || bekreft === 'avpubliser'} data-test="valg-avpubliser">Avpubliser</button>
                      {/if}
                      <span class="luft"></span>
                      <button class="knapp liten fare" onclick={() => (bekreft = 'slett')} disabled={!!aapner || bekreft === 'slett'} data-test="valg-slett">Slett</button>
                    </div>
                    {#if bekreft === 'avpubliser'}
                      <div class="bekreft" role="alert" data-test="valg-bekreft">
                        <span>Innlegget forsvinner fra nettstedet og blir et utkast. Du kan publisere det igjen senere.</span>
                        <button class="knapp liten" onclick={() => (bekreft = '')} disabled={!!aapner}>Avbryt</button>
                        <button class="knapp primar liten" onclick={() => tilUtkast(p)} disabled={!!aapner} data-test="valg-avpubliser-ok">Avpubliser</button>
                      </div>
                    {:else if bekreft === 'slett'}
                      <div class="bekreft fare" role="alert" data-test="valg-slett-bekreft">
                        <span>{advarsel(p.status, ulagredeWp.has(p.id)).join(' ')}</span>
                        <button class="knapp liten" onclick={() => (bekreft = '')} disabled={!!aapner}>Avbryt</button>
                        <button class="knapp liten fare fylt" onclick={() => slett(p)} disabled={!!aapner} data-test="valg-slett-ok">Slett</button>
                      </div>
                    {/if}
                    <div class="linje">
                      <span class="k15-kicker">Kopier</span>
                      {#each SPOR as s (s.slug)}
                        <button class="knapp liten" onclick={() => tilAnnet(p, 'forgren', s)} disabled={!!aapner} title="Et nytt innlegg med tittelen, teksten og bildene i dette. Dette røres ikke." data-test="valg-kopi">{s.nytt}</button>
                      {/each}
                    </div>
                    {#if spor && til}
                      <fieldset class="tekst" disabled={!!aapner} data-test="valg-tekst">
                        <legend>Når sporet byttes</legend>
                        <label><input type="radio" bind:group={skrivOm} value={true} /> La Tekst skrive teksten om {tidsbytte(spor, til)}</label>
                        <label><input type="radio" bind:group={skrivOm} value={false} /> Behold teksten som den er</label>
                      </fieldset>
                    {/if}
                  </div>
                {/if}
              </li>
            {/each}
          </ul>
        {/if}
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
    max-height: 60vh;
    overflow: auto;
  }
  .arktopp {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 4px;
  }
  .luft {
    flex: 1;
  }
  .arktopp .antall {
    margin-left: 6px;
  }
  /* En rad med en knapp ved siden av: innlegg som bare kan slettes eller hentes tilbake. */
  .medknapp {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-right: 10px;
  }
  .medknapp .rad {
    flex: 1;
    min-width: 0;
  }
  .rad.stille {
    cursor: default;
  }
  .knapp.fylt {
    background: var(--k15-signal-rod);
    color: var(--k15-hvit);
  }
  .knapp.fylt:hover:not(:disabled) {
    background: var(--k15-signal-rod);
    filter: brightness(0.94);
  }
  .knapp.liten {
    padding: 4px 12px;
    font-size: 11px;
  }
  p.tom {
    padding: 10px;
    text-align: left;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    border-bottom: 1px solid var(--k15-linje);
  }
  li.utvidet {
    background: var(--k15-flate);
  }
  .rad {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 10px;
    border: none;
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
    background: var(--k15-hvit);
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
  .valg {
    padding: 2px 10px 12px 13px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    font-size: 13px;
  }
  .linje {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .k15-kicker {
    font-family: var(--k15-font-heading);
    font-size: 10px;
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    min-width: 72px;
  }
  .bekreft {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border: 1px solid var(--k15-signal-gul);
    border-radius: 8px;
    background: var(--k15-hvit);
    color: var(--k15-blaagraa-mork);
  }
  .bekreft.fare {
    border-color: var(--k15-signal-rod);
  }
  .bekreft span {
    flex: 1;
    min-width: 200px;
  }
  .tekst {
    border: 1px solid var(--k15-linje);
    border-radius: 8px;
    padding: 6px 12px 8px;
    margin: 0;
    background: var(--k15-hvit);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .tekst legend {
    font-family: var(--k15-font-heading);
    font-size: 10px;
    letter-spacing: 1.5px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    padding: 0 4px;
  }
  .tekst label {
    display: flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
  }
  p {
    margin: 6px 0;
  }
</style>
