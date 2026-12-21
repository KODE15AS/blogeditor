<script lang="ts">
  // Rediger et bilde: roter, speilvend, beskjær, og lys og farge. Det
  // blir et nytt bilde i mediebiblioteket, og det gamle står urørt. Uten
  // lys og farge gjør WordPress jobben. Med dem regner nettleseren ut
  // bildet (bildefilter.ts) og laster det opp.
  // Visningen viser bildet slik det blir, og utsnittet er i prosent av det.
  import Ikon from '../Ikon.svelte'
  import { cssFilter, erNoytral, FILTRE, NOYTRAL, regnUt, type Farge } from './bildefilter'
  import { lastOppBilde, rediger, settAlt, type Bildeendring, type Media } from './wp'

  let { media, ferdig, lukk }: { media: Media; ferdig: (ny: Media) => void; lukk: () => void } = $props()

  const FORMATER = [
    { navn: 'Fritt', forhold: 0 },
    { navn: '16:9', forhold: 16 / 9 },
    { navn: '4:3', forhold: 4 / 3 },
    { navn: '1:1', forhold: 1 },
    { navn: '3:4', forhold: 3 / 4 },
  ]
  const HELE = { x: 0, y: 0, b: 100, h: 100 }

  let u = $state({ ...HELE })
  let forhold = $state(0)
  let roter = $state<Bildeendring['roter']>(0)
  let vannrett = $state(false)
  let loddrett = $state(false)
  let farge = $state<Farge>({ ...NOYTRAL })
  let arbeider = $state(false)
  let feil = $state('')
  let flate = $state<HTMLElement | null>(null)

  /** Forholdet mellom bredden og høyden på bildet slik det ligger i biblioteket. */
  const bildeforhold = $derived(media.bredde && media.hoyde ? media.bredde / media.hoyde : 1.5)
  const paaSiden = $derived(roter % 180 !== 0)
  /** Forholdet mellom bredden og høyden på bildet slik det blir. */
  const visForhold = $derived(paaSiden ? 1 / bildeforhold : bildeforhold)
  const visning = $derived((media.storrelser.large ?? media).url)
  const helt = $derived(u.x < 0.5 && u.y < 0.5 && u.b > 99.5 && u.h > 99.5)
  const endret = $derived(roter !== 0 || vannrett || loddrett || !helt || !erNoytral(farge))

  const SKYVERE = [
    { navn: 'Lys', felt: 'lys', min: 50, maks: 150 },
    { navn: 'Kontrast', felt: 'kontrast', min: 50, maks: 150 },
    { navn: 'Metning', felt: 'metning', min: 0, maks: 200 },
  ] as const

  function drei(grader: 90 | 270) {
    roter = ((roter + grader) % 360) as Bildeendring['roter']
    // Utsnittet gjaldt bildet slik det sto.
    u = { ...HELE }
    forhold = 0
  }

  // Bildet speilvendes før det roteres, både her og i WordPress. Står det
  // på siden, er det som ser vannrett ut, loddrett før roteringen.
  function speilvend() {
    if (paaSiden) loddrett = !loddrett
    else vannrett = !vannrett
  }
  function snu() {
    if (paaSiden) vannrett = !vannrett
    else loddrett = !loddrett
  }

  function velgFormat(f: number) {
    forhold = f
    if (!f) return
    // Det største utsnittet med formatet, rundt midten av det som er valgt.
    const midtX = u.x + u.b / 2
    const midtY = u.y + u.h / 2
    let b = u.b
    let h = (b * visForhold) / f
    if (h > 100) {
      h = 100
      b = (h * f) / visForhold
    }
    if (b > 100) {
      b = 100
      h = (b * visForhold) / f
    }
    u = { b, h, x: Math.max(0, Math.min(midtX - b / 2, 100 - b)), y: Math.max(0, Math.min(midtY - h / 2, 100 - h)) }
  }

  type Grep = 'flytt' | 'nv' | 'no' | 'sv' | 'so'

  function dra(e: PointerEvent & { currentTarget: HTMLElement }, grep: Grep) {
    if (!flate || e.button !== 0) return
    e.preventDefault()
    e.stopPropagation()
    const el = e.currentTarget
    try {
      el.setPointerCapture(e.pointerId)
    } catch {}
    const r = flate.getBoundingClientRect()
    const start = { ...u }
    const x0 = e.clientX
    const y0 = e.clientY
    const MIN = 5
    const flytt = (ev: PointerEvent) => {
      const dx = ((ev.clientX - x0) / r.width) * 100
      const dy = ((ev.clientY - y0) / r.height) * 100
      if (grep === 'flytt') {
        u = { ...start, x: Math.max(0, Math.min(start.x + dx, 100 - start.b)), y: Math.max(0, Math.min(start.y + dy, 100 - start.h)) }
        return
      }
      // Hjørnet som dras, flyttes. Det motsatte står.
      let venstre = start.x
      let topp = start.y
      let hoyre = start.x + start.b
      let bunn = start.y + start.h
      if (grep === 'nv' || grep === 'sv') venstre = Math.max(0, Math.min(start.x + dx, hoyre - MIN))
      else hoyre = Math.min(100, Math.max(start.x + start.b + dx, venstre + MIN))
      if (grep === 'nv' || grep === 'no') topp = Math.max(0, Math.min(start.y + dy, bunn - MIN))
      else bunn = Math.min(100, Math.max(start.y + start.h + dy, topp + MIN))
      if (forhold) {
        // Bredden styrer, og høyden følger formatet.
        let b = hoyre - venstre
        let h = (b * visForhold) / forhold
        const plass = grep === 'nv' || grep === 'no' ? bunn : 100 - topp
        if (h > plass) {
          h = plass
          b = (h * forhold) / visForhold
        }
        if (grep === 'nv' || grep === 'sv') venstre = hoyre - b
        else hoyre = venstre + b
        if (grep === 'nv' || grep === 'no') topp = bunn - h
        else bunn = topp + h
      }
      u = { x: venstre, y: topp, b: hoyre - venstre, h: bunn - topp }
    }
    const slipp = () => {
      el.removeEventListener('pointermove', flytt)
      el.removeEventListener('pointerup', slipp)
      el.removeEventListener('pointercancel', slipp)
    }
    el.addEventListener('pointermove', flytt)
    el.addEventListener('pointerup', slipp)
    el.addEventListener('pointercancel', slipp)
  }

  async function bruk() {
    if (!endret) return lukk()
    arbeider = true
    feil = ''
    const endring: Bildeendring = { roter, vannrett, loddrett, utsnitt: helt ? null : { x: u.x, y: u.y, bredde: u.b, hoyde: u.h } }
    try {
      if (erNoytral(farge)) return ferdig(await rediger(media, endring))
      const ny = await lastOppBilde(await regnUt(media, endring, farge), true)
      if (media.alt) {
        await settAlt(ny.id, media.alt).catch(() => null)
        ny.alt = media.alt
      }
      ferdig(ny)
    } catch (e) {
      feil = (e as Error).message
      arbeider = false
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && !arbeider && (e.preventDefault(), lukk())} />

<div class="slor" role="presentation">
  <div class="dialog bred" role="dialog" aria-modal="true" aria-label="Rediger bildet" data-test="bilderedigering">
    <div class="topp">
      <h2>Rediger bildet</h2>
      <div class="verktoy">
        <button class="ikon" title="Roter mot venstre" aria-label="Roter mot venstre" onclick={() => drei(270)} data-test="roter-venstre"><Ikon navn="roter-venstre" /></button>
        <button class="ikon" title="Roter mot høyre" aria-label="Roter mot høyre" onclick={() => drei(90)} data-test="roter-hoyre"><Ikon navn="roter-hoyre" /></button>
        <button class="ikon" title="Speilvend" aria-label="Speilvend" onclick={speilvend} data-test="speilvend"><Ikon navn="speil" /></button>
        <button class="ikon" title="Snu opp ned" aria-label="Snu opp ned" onclick={snu} data-test="snu"><Ikon navn="vend" /></button>
      </div>
      <div class="formater">
        {#each FORMATER as f}
          <button class="knapp" class:aktiv={forhold === f.forhold} onclick={() => velgFormat(f.forhold)} data-test="format">{f.navn}</button>
        {/each}
      </div>
    </div>
    <div class="ramme">
      <div class="flate" bind:this={flate} style="aspect-ratio: {visForhold}; width: min(100%, calc(58vh * {visForhold}))">
        <img
          src={visning}
          alt=""
          draggable="false"
          style="width: {paaSiden ? bildeforhold * 100 : 100}%; height: {paaSiden ? 100 / bildeforhold : 100}%; transform: translate(-50%, -50%) rotate({roter}deg) scale({vannrett ? -1 : 1}, {loddrett ? -1 : 1}); filter: {cssFilter(farge)}"
          data-test="bilderedigering-bilde"
        />
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="utsnitt" style="left: {u.x}%; top: {u.y}%; width: {u.b}%; height: {u.h}%" onpointerdown={(e) => dra(e, 'flytt')} data-test="utsnitt">
          {#each ['nv', 'no', 'sv', 'so'] as const as g}
            <span class="hjorne {g}" onpointerdown={(e) => dra(e, g)}></span>
          {/each}
        </div>
      </div>
    </div>
    <div class="farge">
      {#each SKYVERE as k}
        <label class="skyver">
          <span>{k.navn}</span>
          <input type="range" min={k.min} max={k.maks} step="1" bind:value={farge[k.felt]} ondblclick={() => (farge[k.felt] = 100)} data-test="farge-{k.felt}" />
        </label>
      {/each}
      <div class="filtre">
        {#each FILTRE as f}
          <button class="knapp" class:aktiv={farge.filter === f.css} onclick={() => (farge.filter = f.css)} data-test="filter">{f.navn}</button>
        {/each}
        {#if !erNoytral(farge)}
          <button class="knapp" onclick={() => (farge = { ...NOYTRAL })} title="Lys, kontrast, metning og filter tilbake til bildet slik det var" data-test="farge-null">Nullstill</button>
        {/if}
      </div>
    </div>
    {#if feil}<p class="feil">{feil}</p>{/if}
    <div class="knapper">
      <span class="dempet">Dra i hjørnene for å beskjære. Det gamle bildet står urørt i mediebiblioteket.</span>
      <button class="knapp" onclick={lukk} disabled={arbeider}>Avbryt</button>
      <button class="knapp primar" onclick={bruk} disabled={arbeider || !endret} data-test="bilderedigering-bruk">{arbeider ? 'Lagrer …' : 'Bruk'}</button>
    </div>
  </div>
</div>

<style>
  .topp {
    display: flex;
    align-items: center;
    gap: 16px;
    margin-bottom: 14px;
    flex-wrap: wrap;
  }
  .topp h2 {
    margin: 0;
    font-size: 18px;
  }
  .verktoy,
  .formater {
    display: flex;
    gap: 6px;
  }
  .verktoy {
    padding-right: 10px;
    border-right: 1px solid var(--k15-linje);
  }
  .ramme {
    display: flex;
    justify-content: center;
    background: var(--k15-flate);
    border-radius: 8px;
    padding: 12px;
  }
  .flate {
    position: relative;
    overflow: hidden;
    user-select: none;
    touch-action: none;
    line-height: 0;
  }
  .flate img {
    position: absolute;
    left: 50%;
    top: 50%;
    max-width: none;
    display: block;
    transition: transform 0.2s;
  }
  .farge {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 22px;
    margin-top: 12px;
  }
  .skyver {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: var(--k15-blaagraa-mork);
  }
  .skyver input {
    width: 120px;
    accent-color: var(--k15-beige);
  }
  .filtre {
    display: flex;
    gap: 6px;
    margin-left: auto;
  }
  .utsnitt {
    position: absolute;
    border: 2px solid var(--k15-hvit);
    /* Det som faller utenfor utsnittet, dempes. */
    box-shadow: 0 0 0 9999px rgba(35, 48, 56, 0.55);
    cursor: move;
  }
  /* Hjørnene står innenfor utsnittet, så de synes også ved kanten av bildet. */
  .hjorne {
    position: absolute;
    width: 16px;
    height: 16px;
    background: var(--k15-hvit);
    border: 2px solid var(--k15-beige);
    border-radius: 50%;
  }
  .hjorne.nv {
    left: -2px;
    top: -2px;
    cursor: nwse-resize;
  }
  .hjorne.no {
    right: -2px;
    top: -2px;
    cursor: nesw-resize;
  }
  .hjorne.sv {
    left: -2px;
    bottom: -2px;
    cursor: nesw-resize;
  }
  .hjorne.so {
    right: -2px;
    bottom: -2px;
    cursor: nwse-resize;
  }
  .knapper {
    align-items: center;
  }
  .knapper .dempet {
    margin-right: auto;
  }
</style>
