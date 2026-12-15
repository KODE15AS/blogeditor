<script lang="ts">
  // Beskjær et bilde. WordPress lager et nytt bilde av utsnittet, og det
  // gamle står urørt i mediebiblioteket. Utsnittet er i prosent av bildet.
  import { beskjaer, type Media } from './wp'

  let { media, ferdig, lukk }: { media: Media; ferdig: (ny: Media) => void; lukk: () => void } = $props()

  const FORMATER = [
    { navn: 'Fritt', forhold: 0 },
    { navn: '16:9', forhold: 16 / 9 },
    { navn: '4:3', forhold: 4 / 3 },
    { navn: '1:1', forhold: 1 },
    { navn: '3:4', forhold: 3 / 4 },
  ]

  let u = $state({ x: 10, y: 10, b: 80, h: 80 })
  let forhold = $state(0)
  let arbeider = $state(false)
  let feil = $state('')
  let flate = $state<HTMLElement | null>(null)

  /** Forholdet mellom bredden og høyden på bildet. */
  const bildeforhold = $derived(media.bredde && media.hoyde ? media.bredde / media.hoyde : 1.5)
  const visning = $derived((media.storrelser.large ?? media).url)

  function velgFormat(f: number) {
    forhold = f
    if (!f) return
    // Det største utsnittet med formatet, rundt midten av det som er valgt.
    const midtX = u.x + u.b / 2
    const midtY = u.y + u.h / 2
    let b = u.b
    let h = (b * bildeforhold) / f
    if (h > 100) {
      h = 100
      b = (h * f) / bildeforhold
    }
    if (b > 100) {
      b = 100
      h = (b * bildeforhold) / f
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
        let h = (b * bildeforhold) / forhold
        const plass = grep === 'nv' || grep === 'no' ? bunn : 100 - topp
        if (h > plass) {
          h = plass
          b = (h * forhold) / bildeforhold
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
    arbeider = true
    feil = ''
    try {
      ferdig(await beskjaer(media, { x: u.x, y: u.y, bredde: u.b, hoyde: u.h }))
    } catch (e) {
      feil = (e as Error).message
      arbeider = false
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && !arbeider && (e.preventDefault(), lukk())} />

<div class="slor" role="presentation">
  <div class="dialog bred" role="dialog" aria-modal="true" aria-label="Beskjær bildet" data-test="beskjaer">
    <div class="topp">
      <h2>Beskjær bildet</h2>
      <div class="formater">
        {#each FORMATER as f}
          <button class="knapp" class:aktiv={forhold === f.forhold} onclick={() => velgFormat(f.forhold)} data-test="format">{f.navn}</button>
        {/each}
      </div>
    </div>
    <div class="ramme">
      <div class="flate" bind:this={flate}>
        <img src={visning} alt="" draggable="false" />
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="utsnitt" style="left: {u.x}%; top: {u.y}%; width: {u.b}%; height: {u.h}%" onpointerdown={(e) => dra(e, 'flytt')} data-test="utsnitt">
          {#each ['nv', 'no', 'sv', 'so'] as const as g}
            <span class="hjorne {g}" onpointerdown={(e) => dra(e, g)}></span>
          {/each}
        </div>
      </div>
    </div>
    {#if feil}<p class="feil">{feil}</p>{/if}
    <div class="knapper">
      <span class="dempet">Det gamle bildet står urørt i mediebiblioteket.</span>
      <button class="knapp" onclick={lukk} disabled={arbeider}>Avbryt</button>
      <button class="knapp primar" onclick={bruk} disabled={arbeider} data-test="beskjaer-bruk">{arbeider ? 'Beskjærer …' : 'Beskjær'}</button>
    </div>
  </div>
</div>

<style>
  .topp {
    display: flex;
    align-items: center;
    gap: 16px;
    margin-bottom: 14px;
  }
  .topp h2 {
    margin: 0;
    font-size: 18px;
  }
  .formater {
    display: flex;
    gap: 6px;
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
    user-select: none;
    touch-action: none;
    line-height: 0;
  }
  .flate img {
    max-width: 100%;
    max-height: 58vh;
    display: block;
  }
  .utsnitt {
    position: absolute;
    border: 2px solid var(--k15-hvit);
    /* Det som faller utenfor utsnittet, dempes. */
    box-shadow: 0 0 0 9999px rgba(35, 48, 56, 0.55);
    cursor: move;
  }
  .flate {
    overflow: hidden;
  }
  .hjorne {
    position: absolute;
    width: 16px;
    height: 16px;
    background: var(--k15-hvit);
    border: 2px solid var(--k15-beige);
    border-radius: 50%;
  }
  .hjorne.nv {
    left: -9px;
    top: -9px;
    cursor: nwse-resize;
  }
  .hjorne.no {
    right: -9px;
    top: -9px;
    cursor: nesw-resize;
  }
  .hjorne.sv {
    left: -9px;
    bottom: -9px;
    cursor: nesw-resize;
  }
  .hjorne.so {
    right: -9px;
    bottom: -9px;
    cursor: nwse-resize;
  }
  .knapper {
    align-items: center;
  }
  .knapper .dempet {
    margin-right: auto;
  }
</style>
