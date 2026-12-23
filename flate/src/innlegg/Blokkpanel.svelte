<script lang="ts">
  // Panelet «Blokk»: det som gjelder blokken markøren står i, og som
  // brukes sjeldnere enn det som ligger ved teksten. Hver endring er ett
  // steg i angrehistorikken.
  import type { Editor } from '@tiptap/core'
  import Ikon from '../Ikon.svelte'
  import Bilderedigering from './Bilderedigering.svelte'
  import { fraMedia } from './bilder'
  import { flyttValgt, iTittelen, settAttributter, settTittelstil, slett, valgtBilde, valgtBlokk } from './editor'
  import { lager } from './lager.svelte'
  import { hentMedia, settAlt, type Media } from './wp'

  let {
    editor,
    velgFiler,
  }: {
    editor: Editor
    velgFiler: (bruk: { hva: 'bytt' | 'til-galleri'; id: string }) => void
  } = $props()

  const blokk = $derived.by(() => {
    lager.puls
    return valgtBlokk(editor)
  })
  const bildet = $derived.by(() => {
    lager.puls
    const b = valgtBilde(editor)
    if (!b) return null
    return { ...b, id: String(b.node.attrs.blokkId), iGalleri: editor.state.doc.resolve(b.pos).parent.type.name === 'galleri' }
  })
  const tittelstil = $derived.by(() => {
    lager.puls
    return iTittelen(editor) ? (editor.state.doc.firstChild!.attrs as { justering: string | null; storrelse: number | null }) : null
  })
  const type = $derived(blokk?.node.type.name ?? '')
  const id = $derived(blokk ? String(blokk.node.attrs.blokkId) : '')
  const antall = $derived.by(() => {
    lager.puls
    return editor.state.doc.childCount - 1
  })

  function sett(hvem: string, attributter: Record<string, unknown>) {
    settAttributter(editor, hvem, attributter)
  }

  // Teksten i feltene er ren tekst. I treet er den HTML.
  const somTekst = (html: unknown) =>
    String(html ?? '')
      .replace(/<[^>]*>/g, '')
      .replace(/&lt;/g, '<')
      .replace(/&gt;/g, '>')
      .replace(/&quot;/g, '"')
      .replace(/&amp;/g, '&')
  const somHtml = (tekst: string) => tekst.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

  const NAVN: Record<string, string> = { paragraph: 'Avsnitt', heading: 'Overskrift', blockquote: 'Sitat', bilde: 'Bilde', galleri: 'Galleri' }

  const PLASSERING = [
    { verdi: null, navn: 'I teksten', ikon: 'ingen' },
    { verdi: 'left', navn: 'Til venstre, med teksten rundt', ikon: 'venstre' },
    { verdi: 'center', navn: 'Midtstilt', ikon: 'midt' },
    { verdi: 'right', navn: 'Til høyre, med teksten rundt', ikon: 'hoyre' },
    { verdi: 'wide', navn: 'Bredere enn teksten', ikon: 'bred' },
    { verdi: 'full', navn: 'Hele bredden', ikon: 'full' },
  ]
  const BREDDER = [
    { verdi: null, navn: 'Auto' },
    { verdi: '185px', navn: '25 %' },
    { verdi: '370px', navn: '50 %' },
    { verdi: '555px', navn: '75 %' },
  ]
  const FORMATER = [
    { verdi: null, navn: 'Original' },
    { verdi: '16/9', navn: '16:9' },
    { verdi: '4/3', navn: '4:3' },
    { verdi: '1', navn: '1:1' },
    { verdi: '3/4', navn: '3:4' },
  ]
  const TEKSTJUSTERING = [
    { verdi: null, navn: 'Venstre', ikon: 'tekstvenstre' },
    { verdi: 'center', navn: 'Midtstilt', ikon: 'tekstmidt' },
    { verdi: 'right', navn: 'Høyre', ikon: 'teksthoyre' },
  ]

  // Temaet på kode15.no: 48 px på stor skjerm, 32 på nettbrett og mobil.
  const TITTEL_TEMA = 48
  const TITTELSTORRELSER = [
    { verdi: 32, navn: '32' },
    { verdi: 40, navn: '40' },
    { verdi: null, navn: 'Temaet' },
    { verdi: 56, navn: '56' },
    { verdi: 64, navn: '64' },
  ]

  function settType(nivaa: number) {
    if (nivaa) editor.chain().focus().setNode('heading', { level: nivaa }).run()
    else editor.chain().focus().setParagraph().run()
  }

  /** Alt-teksten følger bildet i mediebiblioteket når den ikke har en der. */
  function altFerdig(mediaId: unknown, alt: string) {
    if (typeof mediaId === 'number' && alt.trim()) settAlt(mediaId, alt.trim()).catch(() => null)
  }

  let redigeres = $state<{ id: string; media: Media } | null>(null)
  let feil = $state('')

  async function aapneRedigering(hvem: string, mediaId: unknown) {
    feil = ''
    if (typeof mediaId !== 'number') {
      feil = 'Bildet er ikke ferdig lastet opp.'
      return
    }
    try {
      redigeres = { id: hvem, media: await hentMedia(mediaId) }
    } catch (e) {
      feil = (e as Error).message
    }
  }

  function redigert(ny: Media) {
    if (!redigeres) return
    // Utsnittet i visningen gjaldt det gamle bildet.
    settAttributter(editor, redigeres.id, { ...fraMedia(ny), aspectRatio: null, scale: null })
    redigeres = null
  }
</script>

<aside class="panel" data-test="blokkpanel">
  {#if bildet}
    {@const a = bildet.node.attrs}
    <h3>Bilde</h3>
    <label class="etikett" for="panel-alt">Alt-tekst</label>
    <textarea
      id="panel-alt"
      class="felt"
      rows="3"
      placeholder="Beskriv bildet for den som ikke ser det"
      value={String(a.alt ?? '')}
      oninput={(e) => sett(bildet.id, { alt: e.currentTarget.value })}
      onblur={(e) => altFerdig(a.mediaId, e.currentTarget.value)}
      data-test="panel-alt"
    ></textarea>
    {#if !bildet.iGalleri}
      <span class="etikett">Plassering</span>
      <div class="rad">
        {#each PLASSERING as p}
          <button class="ikon" class:aktiv={(a.align ?? null) === p.verdi} title={p.navn} aria-label={p.navn} onclick={() => sett(bildet.id, { align: p.verdi })} data-test="panel-plassering"><Ikon navn={p.ikon} /></button>
        {/each}
      </div>
      <span class="etikett">Bredde</span>
      <div class="rad">
        {#each BREDDER as b}
          <button class="valg" class:aktiv={(a.width ?? null) === b.verdi} onclick={() => sett(bildet.id, { width: b.verdi, height: b.verdi ? 'auto' : null })} data-test="panel-bredde">{b.navn}</button>
        {/each}
      </div>
    {/if}
    <span class="etikett">Format</span>
    <div class="rad">
      {#each FORMATER as f}
        <button class="valg" class:aktiv={(a.aspectRatio ?? null) === f.verdi} onclick={() => sett(bildet.id, { aspectRatio: f.verdi, scale: f.verdi ? 'cover' : null })} data-test="panel-format">{f.navn}</button>
      {/each}
    </div>
    <div class="handlinger">
      <button class="knapp" onclick={() => aapneRedigering(bildet.id, a.mediaId)} data-test="panel-rediger">Rediger bildet</button>
      <button class="knapp" onclick={() => velgFiler({ hva: 'bytt', id: bildet.id })} data-test="panel-bytt">Bytt bilde</button>
    </div>
    {#if feil}<p class="feil">{feil}</p>{/if}
    <p class="dempet">Bildeteksten skriver du rett under bildet.</p>
  {/if}

  {#if type === 'galleri' && blokk}
    {@const a = blokk.node.attrs}
    <h3>Galleri</h3>
    <span class="etikett">Kolonner</span>
    <div class="rad">
      {#each [null, 1, 2, 3, 4] as k}
        <button class="valg" class:aktiv={(a.columns ?? null) === k} onclick={() => sett(id, { columns: k })} data-test="panel-kolonner">{k ?? 'Auto'}</button>
      {/each}
    </div>
    <span class="etikett">Bredde</span>
    <div class="rad">
      {#each [{ verdi: null, navn: 'Som teksten' }, { verdi: 'wide', navn: 'Bred' }, { verdi: 'full', navn: 'Hele' }] as b}
        <button class="valg" class:aktiv={(a.align ?? null) === b.verdi} onclick={() => sett(id, { align: b.verdi })} data-test="panel-galleribredde">{b.navn}</button>
      {/each}
    </div>
    <label class="rad kryss">
      <input type="checkbox" checked={a.imageCrop !== false} onchange={(e) => sett(id, { imageCrop: e.currentTarget.checked ? null : false })} data-test="panel-like-hoye" />
      Beskjær bildene like høye
    </label>
    <label class="etikett" for="panel-galleritekst">Tekst under galleriet</label>
    <input id="panel-galleritekst" class="felt" value={somTekst(a.caption)} oninput={(e) => sett(id, { caption: somHtml(e.currentTarget.value) })} data-test="panel-galleritekst" />
    <div class="handlinger">
      <button class="knapp" onclick={() => velgFiler({ hva: 'til-galleri', id })} data-test="panel-flere">Legg til bilder</button>
    </div>
  {/if}

  {#if (type === 'paragraph' || type === 'heading') && blokk}
    {@const a = blokk.node.attrs}
    <h3>{NAVN[type]}</h3>
    <span class="etikett">Type</span>
    <div class="rad">
      {#each [{ nivaa: 0, navn: 'Avsnitt' }, { nivaa: 2, navn: 'H2' }, { nivaa: 3, navn: 'H3' }, { nivaa: 4, navn: 'H4' }] as t}
        <button class="valg" class:aktiv={type === 'paragraph' ? t.nivaa === 0 : a.level === t.nivaa} onmousedown={(e) => e.preventDefault()} onclick={() => settType(t.nivaa)} data-test="panel-type">{t.navn}</button>
      {/each}
    </div>
    <span class="etikett">Justering</span>
    <div class="rad">
      {#each TEKSTJUSTERING as j}
        <button class="ikon" class:aktiv={(a.textAlign ?? null) === j.verdi} title={j.navn} aria-label={j.navn} onmousedown={(e) => e.preventDefault()} onclick={() => sett(id, { textAlign: j.verdi })} data-test="panel-justering"><Ikon navn={j.ikon} /></button>
      {/each}
    </div>
  {/if}

  {#if type === 'blockquote' && blokk}
    <h3>Sitat</h3>
    <label class="etikett" for="panel-kilde">Kilde</label>
    <input id="panel-kilde" class="felt" placeholder="Hvem som sa det" value={somTekst(blokk.node.attrs.citation)} oninput={(e) => sett(id, { citation: somHtml(e.currentTarget.value) })} data-test="panel-kilde" />
  {/if}

  {#if tittelstil}
    {@const storrelse = tittelstil.storrelse ?? TITTEL_TEMA}
    <h3>Tittel</h3>
    <span class="etikett">Justering</span>
    <div class="rad">
      {#each TEKSTJUSTERING as j}
        <button class="ikon" class:aktiv={(tittelstil.justering ?? null) === j.verdi} title={j.navn} aria-label={j.navn} onmousedown={(e) => e.preventDefault()} onclick={() => settTittelstil(editor, { justering: j.verdi as 'center' | 'right' | null })} data-test="panel-tittel-justering"><Ikon navn={j.ikon} /></button>
      {/each}
    </div>
    <span class="etikett">Størrelse (px)</span>
    <div class="rad">
      {#each TITTELSTORRELSER as s}
        <button class="valg" class:aktiv={(tittelstil.storrelse ?? null) === s.verdi} onmousedown={(e) => e.preventDefault()} onclick={() => settTittelstil(editor, { storrelse: s.verdi })} data-test="panel-tittel-storrelse">{s.navn}</button>
      {/each}
    </div>
    <p class="dempet">På nettbrett og mobil blir tittelen {Math.round((storrelse * 32) / TITTEL_TEMA)} px. Tittelen kan ikke flyttes eller slettes, og er ren tekst.</p>
  {:else if blokk}
    <div class="felles">
      <button class="ikon" title="Flytt blokken opp (Alt + pil opp)" aria-label="Flytt opp" disabled={blokk.indeks === 0} onmousedown={(e) => e.preventDefault()} onclick={() => flyttValgt(editor, -1)} data-test="panel-opp"><Ikon navn="opp" /></button>
      <button class="ikon" title="Flytt blokken ned (Alt + pil ned)" aria-label="Flytt ned" disabled={blokk.indeks >= antall - 1} onmousedown={(e) => e.preventDefault()} onclick={() => flyttValgt(editor, 1)} data-test="panel-ned"><Ikon navn="ned" /></button>
      <span class="luft"></span>
      <button class="ikon" title="Slett {NAVN[type]?.toLowerCase() ?? 'blokken'}. Kan angres." aria-label="Slett blokken" onclick={() => slett(editor, id)} data-test="panel-slett"><Ikon navn="slett" /></button>
    </div>
  {:else}
    <h3>Blokk</h3>
    <p class="dempet">Sett markøren i et avsnitt, eller velg et bilde, så står valgene for blokken her.</p>
  {/if}
</aside>

{#if redigeres}
  <Bilderedigering media={redigeres.media} ferdig={redigert} lukk={() => (redigeres = null)} />
{/if}

<style>
  .panel {
    flex: none;
    width: 262px;
    height: 100%;
    overflow: auto;
    background: var(--k15-hvit);
    border-left: 1px solid var(--k15-linje);
    padding: 16px 16px 24px;
    font-size: 13px;
  }
  h3 {
    margin: 0 0 12px;
    font-size: 14px;
  }
  .panel :global(h3:not(:first-child)) {
    margin-top: 24px;
    padding-top: 16px;
    border-top: 1px solid var(--k15-linje);
  }
  .etikett {
    display: block;
    font-family: var(--k15-font-heading);
    font-size: 10px;
    letter-spacing: 1.2px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
    margin: 14px 0 5px;
  }
  .rad {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    align-items: center;
  }
  .rad.kryss {
    margin-top: 14px;
    gap: 8px;
    cursor: pointer;
  }
  .valg {
    border: 1px solid var(--k15-linje);
    border-radius: 8px;
    background: var(--k15-hvit);
    color: var(--k15-blaagraa-mork);
    padding: 4px 9px;
    font-size: 12px;
    cursor: pointer;
  }
  .valg:hover {
    background: var(--k15-flate);
  }
  .valg.aktiv {
    background: var(--k15-blaagraa-mork);
    border-color: var(--k15-blaagraa-mork);
    color: var(--k15-hvit);
  }
  textarea.felt {
    resize: vertical;
    display: block;
  }
  .handlinger {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 16px;
  }
  .felles {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-top: 24px;
    padding-top: 12px;
    border-top: 1px solid var(--k15-linje);
  }
  .luft {
    flex: 1;
  }
  p {
    margin: 12px 0 0;
  }
</style>
