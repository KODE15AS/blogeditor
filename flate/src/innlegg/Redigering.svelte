<script lang="ts">
  // Innlegget i editoren: én visning, der teksten skrives og blokkene
  // flyttes. Det som brukes hele tiden, ligger ved teksten: boblen ved
  // markering, menyen ved «/», grepet ved blokken musen står over, og
  // linjen over et valgt bilde. Det som brukes sjeldnere, ligger i
  // panelet «Blokk» (Blokkpanel.svelte).
  import type { Editor } from '@tiptap/core'
  import { NodeSelection } from '@tiptap/pm/state'
  import { onMount, tick } from 'svelte'
  import Ikon from '../Ikon.svelte'
  import { byttBilde, fraMedia, leggTilIGalleri, rettMidlertidige, settInnBilder } from './bilder'
  import Bilderedigering from './Bilderedigering.svelte'
  import Bildevelger from './Bildevelger.svelte'
  import Blokkpanel from './Blokkpanel.svelte'
  import { flyttTil, lagEditor, settAttributter, settInnHer, slett, toppblokker, valgtBilde, valgtBlokk } from './editor'
  import { meldKontekst } from './kontekst'
  import './innhold.css'
  import { lager } from './lager.svelte'
  import { stilattributt } from './stil'
  import { nyId } from './tre'
  import { hentMedia, type Media } from './wp'

  let {
    panel,
    meld,
  }: {
    /** Panelet «Blokk» er åpent. */
    panel: boolean
    meld: (melding: string, erFeil?: boolean) => void
  } = $props()

  let rulle = $state<HTMLElement | null>(null)
  let spalte = $state<HTMLElement | null>(null)
  let feste = $state<HTMLElement | null>(null)
  let editor = $state.raw<Editor | null>(null)
  let filvelger = $state<HTMLInputElement | null>(null)
  /** Hva filene som velges, skal brukes til. */
  let filbruk: { hva: 'bilde' | 'galleri' } | { hva: 'bytt' | 'til-galleri'; id: string } = { hva: 'bilde' }

  onMount(() => {
    const e = lagEditor(feste!, lager.dokument, {
      endret: () => {
        rettMidlertidige(e)
        lager.merk()
      },
      flyttet: () => {
        lager.puls += 1
        meldKontekst(e)
      },
      filer: (filer, pos) => settInn(filer, pos, false),
      tast,
    })
    editor = e
    lager.editor = e
    // Et innlegg som åpnes, har ingen valgt blokk før det klikkes i det.
    meldKontekst(null)
    // Et nytt innlegg starter i tittelen.
    if (!e.state.doc.firstChild?.content.size) e.commands.focus('start')
    const maaler = new ResizeObserver(() => (lager.puls += 1))
    maaler.observe(feste!)
    return () => {
      maaler.disconnect()
      if (lager.editor === e) lager.editor = null
      meldKontekst(null)
      e.destroy()
    }
  })

  async function settInn(filer: File[], pos: number | null, somGalleri: boolean) {
    if (!editor) return
    const feil = await settInnBilder(editor, filer, pos, somGalleri)
    if (feil.length) meld(feil.join(' '), true)
  }

  /** Bildevelgeren er åpen: et bilde fra mediebiblioteket settes inn der markøren står. */
  let bibliotek = $state(false)

  function settInnFraBibliotek(m: Media) {
    bibliotek = false
    if (!editor) return
    settInnHer(editor, { type: 'bilde', attrs: { blokkId: nyId(), ...fraMedia(m) } })
  }

  function velgFiler(bruk: typeof filbruk) {
    filbruk = bruk
    if (!filvelger) return
    filvelger.multiple = bruk.hva !== 'bytt'
    filvelger.click()
  }

  async function filerValgt(e: Event & { currentTarget: HTMLInputElement }) {
    const filer = Array.from(e.currentTarget.files ?? [])
    e.currentTarget.value = ''
    if (!filer.length || !editor) return
    const bruk = filbruk
    let feil: string[] = []
    if (bruk.hva === 'bytt') feil = [await byttBilde(editor, bruk.id, filer[0])].filter(Boolean)
    else if (bruk.hva === 'til-galleri') feil = await leggTilIGalleri(editor, bruk.id, filer)
    else return settInn(filer, null, bruk.hva === 'galleri')
    if (feil.length) meld(feil.join(' '), true)
  }

  // --- Stedet til noe i dokumentet, målt mot spalten ---

  function rute(fra: number, til: number): { topp: number; bunn: number; venstre: number; hoyre: number } | null {
    if (!editor || !spalte) return null
    try {
      const a = editor.view.coordsAtPos(fra)
      const b = editor.view.coordsAtPos(til)
      const s = spalte.getBoundingClientRect()
      return { topp: Math.min(a.top, b.top) - s.top, bunn: Math.max(a.bottom, b.bottom) - s.top, venstre: Math.min(a.left, b.left) - s.left, hoyre: Math.max(a.right, b.right) - s.left }
    } catch {
      return null
    }
  }

  function nodeRute(pos: number): { topp: number; bunn: number; venstre: number; hoyre: number } | null {
    const dom = editor?.view.nodeDOM(pos)
    if (!(dom instanceof HTMLElement) || !spalte) return null
    const r = dom.getBoundingClientRect()
    const s = spalte.getBoundingClientRect()
    return { topp: r.top - s.top, bunn: r.bottom - s.top, venstre: r.left - s.left, hoyre: r.right - s.left }
  }

  // --- Boblen ved markering: fet, kursiv, lenke, overskrift og sitat ---

  /** Lenkefeltet i boblen er åpent, med adressen som står der. */
  let lenke = $state<{ href: string; fra: number; til: number } | null>(null)
  let lenkefelt = $state<HTMLInputElement | null>(null)

  const boble = $derived.by(() => {
    lager.puls
    if (!editor) return null
    if (lenke) {
      const r = rute(lenke.fra, lenke.til)
      return r ? { ...r, midt: (r.venstre + r.hoyre) / 2 } : null
    }
    const sel = editor.state.selection
    if (!editor.isFocused || sel.empty || sel instanceof NodeSelection) return null
    if (sel.$from.parent.type.name === 'tittel') return null
    const r = rute(sel.from, sel.to)
    return r ? { ...r, midt: (r.venstre + r.hoyre) / 2 } : null
  })

  const aktiv = $derived.by(() => {
    lager.puls
    const e = editor
    if (!e) return { fet: false, kursiv: false, lenke: false, h2: false, h3: false, sitat: false, iBildetekst: false }
    return {
      fet: e.isActive('bold'),
      kursiv: e.isActive('italic'),
      lenke: e.isActive('link'),
      h2: e.isActive('heading', { level: 2 }),
      h3: e.isActive('heading', { level: 3 }),
      sitat: e.isActive('blockquote'),
      iBildetekst: e.state.selection.$from.parent.type.name === 'bilde',
    }
  })

  async function aapneLenke() {
    if (!editor) return
    const { from, to } = editor.state.selection
    lenke = { href: String(editor.getAttributes('link').href ?? ''), fra: from, til: to }
    await tick()
    lenkefelt?.focus()
    lenkefelt?.select()
  }

  function settLenke() {
    if (!editor || !lenke) return
    let href = lenke.href.trim()
    // «kode15.no» er en adresse, ikke en sti på denne siden.
    if (href && !/^(https?:|mailto:|tel:|\/|#)/i.test(href)) href = `https://${href}`
    const kjede = editor.chain().focus().setTextSelection({ from: lenke.fra, to: lenke.til })
    if (href) kjede.extendMarkRange('link').setLink({ href }).run()
    else kjede.extendMarkRange('link').unsetLink().run()
    lenke = null
  }

  // --- Menyen ved «/»: sett inn overskrift, bilde, galleri og sitat ---

  type Kommando = { navn: string; om: string; ikon: string; ord: string; kjor: (e: Editor) => void }
  const KOMMANDOER: Kommando[] = [
    { navn: 'Tekst', om: 'Et vanlig avsnitt', ikon: 'avsnitt', ord: 'avsnitt paragraf tekstboks paragraph', kjor: (e) => e.chain().focus().setParagraph().run() },
    { navn: 'Overskrift', om: 'Mellomtittel i teksten', ikon: 'H2', ord: 'h2 tittel heading', kjor: (e) => e.chain().focus().setNode('heading', { level: 2 }).run() },
    { navn: 'Underoverskrift', om: 'Mindre mellomtittel', ikon: 'H3', ord: 'h3 heading', kjor: (e) => e.chain().focus().setNode('heading', { level: 3 }).run() },
    { navn: 'Bilde', om: 'Last opp ett eller flere bilder', ikon: 'bilde', ord: 'foto image', kjor: () => velgFiler({ hva: 'bilde' }) },
    { navn: 'Fra biblioteket', om: 'Et bilde som ligger i WordPress fra før', ikon: 'bilde', ord: 'bibliotek media bilde', kjor: () => (bibliotek = true) },
    { navn: 'Galleri', om: 'Flere bilder ved siden av hverandre', ikon: 'galleri', ord: 'bilder gallery', kjor: () => velgFiler({ hva: 'galleri' }) },
    { navn: 'Sitat', om: 'Uthevet sitat, med kilde', ikon: 'sitat', ord: 'quote blockquote', kjor: (e) => e.chain().focus().setBlockquote().run() },
  ]

  let skraaValgt = $state(0)
  /** Teksten menyen ble lukket på med Escape. Den åpnes ikke igjen for den samme. */
  let skraaLukket = $state<string | null>(null)

  const skraa = $derived.by(() => {
    lager.puls
    if (!editor || !editor.isFocused) return null
    const sel = editor.state.selection
    const fra = sel.$from
    if (!sel.empty || fra.depth !== 1 || fra.parent.type.name !== 'paragraph') return null
    const tekst = fra.parent.textContent
    if (!tekst.startsWith('/') || fra.parentOffset !== tekst.length || tekst === skraaLukket) return null
    const sok = tekst.slice(1).toLowerCase()
    const valg = KOMMANDOER.filter((k) => k.navn.toLowerCase().startsWith(sok) || k.ord.split(' ').some((o) => o.startsWith(sok)))
    const r = rute(fra.start(), fra.end())
    return valg.length && r ? { valg, fra: fra.start(), til: fra.end(), ...r } : null
  })

  $effect(() => {
    if (!skraa || skraaValgt >= skraa.valg.length) skraaValgt = 0
  })

  function kjor(k: Kommando) {
    if (!editor || !skraa) return
    editor.chain().focus().deleteRange({ from: skraa.fra, to: skraa.til }).run()
    k.kjor(editor)
  }

  function tast(e: KeyboardEvent): boolean {
    if (!skraa) return false
    if (e.key === 'ArrowDown') skraaValgt = (skraaValgt + 1) % skraa.valg.length
    else if (e.key === 'ArrowUp') skraaValgt = (skraaValgt + skraa.valg.length - 1) % skraa.valg.length
    else if (e.key === 'Enter' || e.key === 'Tab') kjor(skraa.valg[skraaValgt])
    else if (e.key === 'Escape') skraaLukket = editor?.state.selection.$from.parent.textContent ?? null
    else return false
    e.preventDefault()
    return true
  }

  /** «+» ved en tom linje åpner den samme menyen. */
  const tomLinje = $derived.by(() => {
    lager.puls
    if (!editor || !editor.isFocused || skraa) return null
    const sel = editor.state.selection
    const fra = sel.$from
    if (!sel.empty || fra.depth !== 1 || fra.parent.type.name !== 'paragraph' || fra.parent.content.size) return null
    return nodeRute(fra.before(1))
  })

  function aapneMeny() {
    skraaLukket = null
    editor?.chain().focus().insertContent('/').run()
  }

  // --- Linjen over et valgt bilde: justering, bytt og slett ---

  const bildet = $derived.by(() => {
    lager.puls
    if (!editor || lenke) return null
    const b = valgtBilde(editor)
    if (!b) return null
    const r = nodeRute(b.pos)
    const sted = editor.state.doc.resolve(b.pos)
    return r ? { ...b, ...r, id: String(b.node.attrs.blokkId), iGalleri: sted.parent.type.name === 'galleri' } : null
  })

  function juster(id: string, align: string, naa: unknown) {
    if (editor) settAttributter(editor, id, { align: naa === align ? null : align })
  }

  /** Bildet som redigeres (Bilderedigering.svelte). */
  let redigeres = $state<{ id: string; media: Media } | null>(null)

  async function rediger(id: string, mediaId: unknown) {
    if (typeof mediaId !== 'number') return meld('Bildet er ikke ferdig lastet opp.', true)
    try {
      redigeres = { id, media: await hentMedia(mediaId) }
    } catch (e) {
      meld((e as Error).message, true)
    }
  }

  function redigert(ny: Media) {
    const r = redigeres
    redigeres = null
    // Formatet i visningen gjaldt det gamle bildet.
    if (r && editor) settAttributter(editor, r.id, { ...fraMedia(ny), aspectRatio: null, scale: null })
  }

  // --- Grepet ved blokken musen står over: dra, eller ny blokk under ---

  type Kort = { id: string; indeks: number; topp: number; bunn: number; valgt: boolean }
  const kort = $derived.by((): Kort[] => {
    lager.puls
    if (!editor) return []
    const valgt = valgtBlokk(editor)
    return toppblokker(editor).flatMap((p) => {
      const r = nodeRute(p.pos)
      return r ? [{ id: String(p.node.attrs.blokkId), indeks: p.indeks, topp: r.topp, bunn: r.bunn, valgt: valgt?.indeks === p.indeks }] : []
    })
  })

  /** Kortet som dras, og plassen det slippes på. */
  let dra = $state<{ fra: number; til: number } | null>(null)
  /** Blokken musen står over. Et bilde ved siden av tekst er innenfor teksten, så den minste vinner. */
  let pek = $state<number | null>(null)

  function pekPaa(e: PointerEvent) {
    // Står musen på grepet, gjelder det fortsatt blokken det står ved.
    if (!spalte || dra || (e.target instanceof Element && e.target.closest('.grep'))) return
    const y = e.clientY - spalte.getBoundingClientRect().top
    const under = kort.filter((k) => y >= k.topp - 6 && y <= k.bunn + 6).sort((a, b) => a.bunn - a.topp - (b.bunn - b.topp))
    pek = under[0]?.indeks ?? null
  }

  const synlige = $derived(kort.filter((k) => dra?.fra === k.indeks || (!dra && pek === k.indeks && !(tomLinje && k.valgt))))

  const slipplinje = $derived.by(() => {
    if (!dra || !kort.length) return null
    if (dra.til === dra.fra || dra.til === dra.fra + 1) return null
    return dra.til >= kort.length ? kort[kort.length - 1].bunn + 5 : kort[dra.til].topp - 7
  })

  function startDra(e: PointerEvent & { currentTarget: HTMLElement }, k: Kort) {
    if (e.button !== 0) return
    e.preventDefault()
    const el = e.currentTarget
    try {
      el.setPointerCapture(e.pointerId)
    } catch {}
    dra = { fra: k.indeks, til: k.indeks }
    const flytt = (ev: PointerEvent) => {
      if (!spalte || !rulle || !dra) return
      const y = ev.clientY - spalte.getBoundingClientRect().top
      // Plassen er etter alle kortene som har midten sin over pekeren.
      dra = { fra: dra.fra, til: kort.filter((x) => (x.topp + x.bunn) / 2 < y).length }
      // Nær kanten ruller innlegget, så et kort kan dras lenger enn skjermen.
      const r = rulle.getBoundingClientRect()
      if (ev.clientY < r.top + 70) rulle.scrollBy(0, -24)
      else if (ev.clientY > r.bottom - 70) rulle.scrollBy(0, 24)
    }
    const slipp = (ev: PointerEvent) => {
      el.removeEventListener('pointermove', flytt)
      el.removeEventListener('pointerup', slipp)
      el.removeEventListener('pointercancel', slipp)
      const d = dra
      dra = null
      if (d && editor && ev.type === 'pointerup') flyttTil(editor, d.fra, d.til)
    }
    el.addEventListener('pointermove', flytt)
    el.addEventListener('pointerup', slipp)
    el.addEventListener('pointercancel', slipp)
  }

  function velgKort(k: Kort) {
    const p = editor && toppblokker(editor)[k.indeks]
    if (!editor || !p) return
    if (p.node.isTextblock) editor.commands.focus(p.pos + 1)
    else editor.chain().focus().setNodeSelection(p.pos).run()
  }

  /** Et tomt avsnitt etter kortet, med menyen åpen. */
  function nyttEtter(k: Kort) {
    const p = editor && toppblokker(editor)[k.indeks]
    if (!editor || !p) return
    const sted = p.pos + p.node.nodeSize
    skraaLukket = null
    editor
      .chain()
      .insertContentAt(sted, { type: 'paragraph', content: [{ type: 'text', text: '/' }] })
      .focus(sted + 2)
      .run()
  }
</script>

<div class="rute">
  <div class="rulle" bind:this={rulle}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="ark innlegg" style={stilattributt(lager.felter.stil)} onpointermove={pekPaa} onpointerleave={() => (pek = null)} data-test="innlegg">
      <div class="spalte" bind:this={spalte}>
        <div bind:this={feste} data-test="editor"></div>

        {#each synlige as k (k.id)}
            <div class="grep" class:valgt={k.valgt} class:dras={dra?.fra === k.indeks} style="top: {k.topp}px" data-test="kort">
              <button class="ikon ny" title="Ny blokk under denne: tekst, overskrift, bilde, galleri eller sitat" aria-label="Ny blokk under" onmousedown={(e) => e.preventDefault()} onclick={() => nyttEtter(k)} data-test="ny-under">
                <Ikon navn="pluss" />
              </button>
              <button class="ikon dra" title="Dra for å flytte blokken. Alt + pil opp eller ned flytter den også." aria-label="Flytt blokken" onpointerdown={(e) => startDra(e, k)} onclick={() => velgKort(k)} data-test="dra">
                <Ikon navn="grep" tykk />
              </button>
            </div>
        {/each}
        {#if slipplinje !== null}<div class="slipplinje" style="top: {slipplinje}px" data-test="slipplinje"></div>{/if}

        {#if tomLinje}
          <button class="ikon pluss" style="top: {tomLinje.topp - 2}px" title="Sett inn overskrift, bilde, galleri eller sitat. Du kan også skrive /" aria-label="Sett inn" onmousedown={(e) => e.preventDefault()} onclick={aapneMeny} data-test="sett-inn">
            <Ikon navn="pluss" />
          </button>
        {/if}

        {#if boble}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="flyt boble" style="top: {boble.topp - 46}px; left: {boble.midt}px" onmousedown={(e) => !(e.target instanceof HTMLInputElement) && e.preventDefault()} data-test="boble">
            {#if lenke}
              <input
                class="lenkefelt"
                bind:this={lenkefelt}
                bind:value={lenke.href}
                placeholder="Lim inn eller skriv en adresse"
                spellcheck="false"
                onkeydown={(e) => (e.key === 'Enter' ? (e.preventDefault(), settLenke()) : e.key === 'Escape' ? (e.preventDefault(), (lenke = null), editor?.commands.focus()) : null)}
                data-test="lenkefelt"
              />
              <button class="ikon" title="Bruk adressen" aria-label="Bruk adressen" onclick={settLenke} data-test="lenke-ok"><Ikon navn="hake" /></button>
              {#if aktiv.lenke}<button class="ikon" title="Fjern lenken" aria-label="Fjern lenken" onclick={() => ((lenke!.href = ''), settLenke())} data-test="lenke-fjern"><Ikon navn="slett" /></button>{/if}
            {:else}
              <button class="ikon bokstav" class:aktiv={aktiv.fet} title="Fet (Ctrl+B)" onclick={() => editor?.chain().focus().toggleBold().run()} data-test="fet"><strong>F</strong></button>
              <button class="ikon bokstav" class:aktiv={aktiv.kursiv} title="Kursiv (Ctrl+I)" onclick={() => editor?.chain().focus().toggleItalic().run()} data-test="kursiv"><em>K</em></button>
              <button class="ikon" class:aktiv={aktiv.lenke} title="Lenke" aria-label="Lenke" onclick={aapneLenke} data-test="lenke"><Ikon navn="lenke" /></button>
              {#if !aktiv.iBildetekst}
                <span class="strek"></span>
                <button class="ikon bokstav" class:aktiv={aktiv.h2} title="Overskrift (Ctrl+Alt+2)" onclick={() => editor?.chain().focus().toggleHeading({ level: 2 }).run()} data-test="h2">H2</button>
                <button class="ikon bokstav" class:aktiv={aktiv.h3} title="Underoverskrift (Ctrl+Alt+3)" onclick={() => editor?.chain().focus().toggleHeading({ level: 3 }).run()} data-test="h3">H3</button>
                <button class="ikon" class:aktiv={aktiv.sitat} title="Sitat" aria-label="Sitat" onclick={() => editor?.chain().focus().toggleBlockquote().run()} data-test="sitat"><Ikon navn="sitat" /></button>
              {/if}
            {/if}
          </div>
        {/if}

        {#if bildet && !boble && !dra}
          {@const a = bildet.node.attrs}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="flyt bildelinje" style="top: {bildet.topp - 46}px; left: {(bildet.venstre + bildet.hoyre) / 2}px" onmousedown={(e) => e.preventDefault()} data-test="bildelinje">
            {#if !bildet.iGalleri}
              <button class="ikon" class:aktiv={a.align === 'left'} title="Til venstre, med teksten rundt" aria-label="Til venstre" onclick={() => juster(bildet.id, 'left', a.align)} data-test="bilde-venstre"><Ikon navn="venstre" /></button>
              <button class="ikon" class:aktiv={a.align === 'center'} title="Midtstilt" aria-label="Midtstilt" onclick={() => juster(bildet.id, 'center', a.align)} data-test="bilde-midt"><Ikon navn="midt" /></button>
              <button class="ikon" class:aktiv={a.align === 'right'} title="Til høyre, med teksten rundt" aria-label="Til høyre" onclick={() => juster(bildet.id, 'right', a.align)} data-test="bilde-hoyre"><Ikon navn="hoyre" /></button>
              <button class="ikon" class:aktiv={a.align === 'wide'} title="Bredere enn teksten" aria-label="Bred" onclick={() => juster(bildet.id, 'wide', a.align)} data-test="bilde-bred"><Ikon navn="bred" /></button>
              <span class="strek"></span>
            {/if}
            <button class="ikon" title="Rediger bildet: roter, speilvend og beskjær" aria-label="Rediger bildet" onclick={() => rediger(bildet.id, a.mediaId)} data-test="bilde-rediger"><Ikon navn="beskjaer" /></button>
            <button class="ikon" title="Bytt bildet" aria-label="Bytt bildet" onclick={() => velgFiler({ hva: 'bytt', id: bildet.id })} data-test="bilde-bytt"><Ikon navn="bytt" /></button>
            <button class="ikon" title="Slett bildet" aria-label="Slett bildet" onclick={() => editor && slett(editor, bildet.id)} data-test="bilde-slett"><Ikon navn="slett" /></button>
          </div>
        {/if}

        {#if skraa}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="flyt meny" style="top: {skraa.bunn + 6}px; left: {skraa.venstre}px" onmousedown={(e) => e.preventDefault()} role="listbox" tabindex="-1" data-test="skraastrekmeny">
            {#each skraa.valg as k, i}
              <button class:valgt={i === skraaValgt} role="option" aria-selected={i === skraaValgt} onmouseenter={() => (skraaValgt = i)} onclick={() => kjor(k)} data-test="kommando">
                <span class="merke">{#if k.ikon.startsWith('H')}{k.ikon}{:else}<Ikon navn={k.ikon} />{/if}</span>
                <span><strong>{k.navn}</strong><span class="dempet">{k.om}</span></span>
              </button>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  </div>

  {#if panel && editor}
    <Blokkpanel {editor} {velgFiler} />
  {/if}
</div>

{#if redigeres}
  <Bilderedigering media={redigeres.media} ferdig={redigert} lukk={() => (redigeres = null)} />
{/if}

{#if bibliotek}
  <Bildevelger tittel="Sett inn et bilde fra biblioteket" velg={settInnFraBibliotek} lukk={() => (bibliotek = false)} />
{/if}

<input bind:this={filvelger} class="skjult" type="file" accept="image/jpeg,image/png,image/gif,image/webp,image/avif" onchange={filerValgt} tabindex="-1" aria-hidden="true" data-test="bildefiler" />

<style>
  .rute {
    height: 100%;
    display: flex;
    min-height: 0;
  }
  .rulle {
    flex: 1;
    min-width: 0;
    overflow: auto;
    padding: 24px 28px 40vh;
  }
  /* Arket: innlegget på hvit bunn, som på nettsiden. */
  .ark {
    --marg: 56px;
    background: var(--editor-bakgrunn);
    border: 1px solid var(--k15-linje);
    border-radius: var(--k15-radius-kort);
    max-width: calc(var(--editor-bred) + 2 * var(--marg));
    margin: 0 auto;
    padding: 36px var(--marg) 64px;
    min-height: calc(100% + 30vh);
  }
  .spalte {
    position: relative;
  }
  .skjult {
    display: none;
  }

  /* Det som flyter over teksten. */
  .flyt {
    position: absolute;
    z-index: 6;
    background: var(--k15-hvit);
    border: 1px solid var(--k15-linje);
    border-radius: 10px;
    box-shadow: 0 10px 30px rgba(78, 71, 64, 0.16);
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 4px;
    font-family: var(--k15-font-body);
    font-size: 13px;
    line-height: 1.4;
    color: var(--k15-skifer);
    white-space: nowrap;
  }
  .boble,
  .bildelinje {
    transform: translateX(-50%);
  }
  .bokstav {
    font-size: 13px;
    min-width: 30px;
    font-family: var(--k15-font-heading);
  }
  .strek {
    width: 1px;
    height: 18px;
    background: var(--k15-linje);
    margin: 0 3px;
  }
  .lenkefelt {
    border: none;
    outline: none;
    width: 280px;
    padding: 4px 8px;
    background: none;
  }
  .meny {
    flex-direction: column;
    align-items: stretch;
    padding: 6px;
    min-width: 290px;
  }
  .meny button {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 7px 10px;
    border: none;
    border-radius: 8px;
    background: none;
    text-align: left;
    cursor: pointer;
  }
  .meny button.valgt {
    background: var(--k15-flate);
  }
  .meny .merke {
    width: 32px;
    height: 32px;
    flex: none;
    display: grid;
    place-items: center;
    border: 1px solid var(--k15-linje);
    border-radius: 8px;
    font-family: var(--k15-font-heading);
    font-size: 12px;
    color: var(--k15-blaagraa-mork);
    background: var(--k15-hvit);
  }
  .meny strong {
    display: block;
    font-weight: 600;
  }
  .pluss {
    position: absolute;
    left: -58px;
    z-index: 5;
    color: var(--k15-blaagraa-lys);
  }

  /* «+» og grepet til venstre for blokken musen står over, på første linje. */
  .grep {
    position: absolute;
    left: -58px;
    width: 54px;
    display: flex;
    align-items: center;
    padding-top: 1px;
    color: var(--k15-blaagraa-lys);
  }
  .grep .ikon {
    min-width: 27px;
    height: 27px;
    padding: 0;
  }
  .grep .dra {
    cursor: grab;
    touch-action: none;
  }
  .grep.dras .dra {
    cursor: grabbing;
    background: var(--k15-beige);
    color: var(--k15-hvit);
  }
  .grep.valgt::after {
    content: '';
    position: absolute;
    right: -4px;
    top: 3px;
    height: 24px;
    width: 3px;
    border-radius: 2px;
    background: var(--k15-beige);
  }
  .grep .ny {
    color: var(--k15-blaagraa-lys);
  }
  .grep.dras .ny {
    visibility: hidden;
  }
  .slipplinje {
    position: absolute;
    left: 0;
    right: 0;
    height: 3px;
    border-radius: 2px;
    background: var(--k15-beige);
    z-index: 5;
    pointer-events: none;
  }
</style>
