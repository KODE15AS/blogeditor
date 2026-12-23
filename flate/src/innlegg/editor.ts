// Editoren: skjemaet (skjema.ts) med oppførselen rundt, og handlingene
// på blokker. Hver handling er én transaksjon, og dermed ett steg i
// angrehistorikken, enten den kommer fra brukeren eller fra en agent.
import { Editor, Extension } from '@tiptap/core'
import { Dropcursor, Focus, Gapcursor, Placeholder, TrailingNode, UndoRedo } from '@tiptap/extensions'
import type { Node as PmNode } from '@tiptap/pm/model'
import { NodeSelection, Plugin, PluginKey, TextSelection } from '@tiptap/pm/state'
import { fraDokument, fraNode, tilDokument, tilNode, utenTommeSist, type Dokument, type Node, type Tittelstil } from './adapter'
import { skjema } from './skjema'
import type { Blokk } from './tre'

export type Hendelser = {
  /** Dokumentet er endret. */
  endret: () => void
  /** Markøren eller markeringen er flyttet, eller dokumentet er endret. */
  flyttet: () => void
  /** Bildefiler er limt inn eller sluppet. `pos` er stedet de ble sluppet. */
  filer: (filer: File[], pos: number | null) => void
  /** En tast, før editoren får den. Sann: tasten er brukt (menyen ved «/»). */
  tast: (e: KeyboardEvent) => boolean
}

function bilder(liste: FileList | null | undefined): File[] {
  return Array.from(liste ?? []).filter((f) => f.type.startsWith('image/'))
}

export function lagEditor(element: HTMLElement, dokument: Dokument, h: Hendelser): Editor {
  const Oppforsel = Extension.create({
    name: 'oppforsel',
    addKeyboardShortcuts() {
      return {
        'Mod-Alt-2': () => this.editor.commands.toggleHeading({ level: 2 }),
        'Mod-Alt-3': () => this.editor.commands.toggleHeading({ level: 3 }),
        'Mod-Alt-4': () => this.editor.commands.toggleHeading({ level: 4 }),
        'Mod-Alt-0': () => this.editor.commands.setParagraph(),
        'Alt-ArrowUp': () => flyttValgt(this.editor, -1),
        'Alt-ArrowDown': () => flyttValgt(this.editor, 1),
      }
    },
    addProseMirrorPlugins() {
      return [
        new Plugin({
          key: new PluginKey('oppforsel'),
          props: {
            handleKeyDown: (_view, e) => h.tast(e),
            // Et klikk på et bilde velger bildet. Et klikk i bildeteksten skriver der.
            handleClickOn(view, _pos, node, nodePos, e) {
              if (node.type.name !== 'bilde' || !(e.target instanceof HTMLImageElement)) return false
              view.dispatch(view.state.tr.setSelection(NodeSelection.create(view.state.doc, nodePos)))
              return true
            },
            handlePaste(_view, e) {
              const filer = bilder(e.clipboardData?.files)
              if (!filer.length) return false
              h.filer(filer, null)
              return true
            },
            handleDrop(view, e) {
              const filer = bilder(e.dataTransfer?.files)
              if (!filer.length) return false
              e.preventDefault()
              h.filer(filer, view.posAtCoords({ left: e.clientX, top: e.clientY })?.pos ?? null)
              return true
            },
          },
        }),
      ]
    },
  })

  return new Editor({
    element,
    extensions: [
      ...skjema,
      UndoRedo.configure({ depth: 200 }),
      Dropcursor.configure({ color: 'var(--k15-beige)', width: 3 }),
      Gapcursor,
      Focus.configure({ className: 'har-fokus', mode: 'deepest' }),
      TrailingNode.configure({ node: 'paragraph', notAfter: ['paragraph'] }),
      Placeholder.configure({
        showOnlyCurrent: false,
        includeChildren: true,
        placeholder: ({ node }) => (node.type.name === 'tittel' ? 'Tittel' : node.type.name === 'bilde' ? 'Skriv en bildetekst' : node.type.name === 'heading' ? 'Overskrift' : 'Skriv, eller trykk / for å sette inn'),
      }),
      Oppforsel,
    ],
    content: dokument,
    injectCSS: false,
    editorProps: { attributes: { class: 'innhold', spellcheck: 'true', lang: 'nb' } },
    onUpdate: () => h.endret(),
    onTransaction: () => h.flyttet(),
    onFocus: () => h.flyttet(),
    onBlur: () => h.flyttet(),
  })
}

// --- Lese ---

export type Plass = { node: PmNode; pos: number; indeks: number }

/** Blokkene på toppnivå, uten tittelen. */
export function toppblokker(editor: Editor): Plass[] {
  const ut: Plass[] = []
  editor.state.doc.forEach((node, pos) => {
    if (node.type.name !== 'tittel') ut.push({ node, pos, indeks: ut.length })
  })
  return ut
}

/** Blokken med id-en, på toppnivå eller inne i et galleri eller et sitat. */
export function finnBlokk(editor: Editor, id: string): { node: PmNode; pos: number; topp: boolean } | null {
  let funnet: { node: PmNode; pos: number; topp: boolean } | null = null
  editor.state.doc.descendants((node, pos, forelder) => {
    if (funnet) return false
    if (node.attrs.blokkId === id) funnet = { node, pos, topp: forelder === editor.state.doc }
    return node.type.name === 'galleri' || node.type.name === 'blockquote'
  })
  return funnet
}

/** Blokken på toppnivå som markøren står i. `null` i tittelen. */
export function valgtBlokk(editor: Editor): Plass | null {
  const { selection } = editor.state
  const pos = selection instanceof NodeSelection && selection.$from.depth === 0 ? selection.from : selection.$from.depth ? selection.$from.before(1) : -1
  return toppblokker(editor).find((p) => p.pos === pos) ?? null
}

/** Bildet som er valgt, eller som markøren står i bildeteksten til. */
export function valgtBilde(editor: Editor): { node: PmNode; pos: number } | null {
  const { selection } = editor.state
  if (selection instanceof NodeSelection && selection.node.type.name === 'bilde') return { node: selection.node, pos: selection.from }
  const { $from } = selection
  for (let d = $from.depth; d > 0; d--) if ($from.node(d).type.name === 'bilde') return { node: $from.node(d), pos: $from.before(d) }
  return null
}

/** Tittelen, stilen på den og treet, slik de lagres. */
export function innholdet(editor: Editor): { tittel: string; tittelstil: Tittelstil; blokker: Blokk[] } {
  const { tittel, tittelstil, blokker } = fraDokument(editor.getJSON() as Dokument)
  return { tittel, tittelstil, blokker: utenTommeSist(blokker) }
}

/** Står markøren i tittelen? */
export function iTittelen(editor: Editor): boolean {
  return editor.state.selection.$from.parent.type.name === 'tittel'
}

// --- Endre ---

function noder(editor: Editor, blokker: Blokk[]): PmNode[] {
  return blokker.map((b) => editor.schema.nodeFromJSON(tilNode(b)))
}

/** Stedet rett etter blokken, eller først («start») eller sist («slutt»). */
function stedEtter(editor: Editor, etter: string): number | null {
  const topp = toppblokker(editor)
  if (etter === 'start') return editor.state.doc.firstChild!.nodeSize
  if (etter === 'slutt') {
    // Det tomme avsnittet editoren holder nederst, skal fortsatt stå sist.
    const siste = topp[topp.length - 1]
    return siste && siste.node.type.name === 'paragraph' && siste.node.content.size === 0 ? siste.pos : editor.state.doc.content.size
  }
  const p = topp.find((x) => x.node.attrs.blokkId === etter)
  return p ? p.pos + p.node.nodeSize : null
}

/** Setter blokker inn etter en blokk. Usann: fant ikke blokken. */
export function settInn(editor: Editor, etter: string, blokker: Blokk[]): boolean {
  const sted = stedEtter(editor, etter)
  if (sted === null) return false
  if (blokker.length) editor.view.dispatch(editor.state.tr.insert(sted, noder(editor, blokker)).scrollIntoView())
  return true
}

/** Bytter en blokk på toppnivå med andre. */
export function erstatt(editor: Editor, id: string, blokker: Blokk[]): boolean {
  const p = toppblokker(editor).find((x) => x.node.attrs.blokkId === id)
  if (!p || !blokker.length) return false
  // Den første nye blokken arver id-en, så agenten kjenner den igjen.
  const nye = [{ ...blokker[0], id } as Blokk, ...blokker.slice(1)]
  editor.view.dispatch(editor.state.tr.replaceWith(p.pos, p.pos + p.node.nodeSize, noder(editor, nye)))
  return true
}

/** Setter attributter på en blokk, også et bilde inne i et galleri. */
export function settAttributter(editor: Editor, id: string, attributter: Record<string, unknown>, iHistorikken = true): boolean {
  const b = finnBlokk(editor, id)
  if (!b) return false
  const tr = editor.state.tr.setNodeMarkup(b.pos, undefined, { ...b.node.attrs, ...attributter })
  if (!iHistorikken) tr.setMeta('addToHistory', false)
  // Et bilde som var valgt, er fortsatt valgt.
  const { selection } = editor.state
  if (selection instanceof NodeSelection && selection.from === b.pos) tr.setSelection(NodeSelection.create(tr.doc, b.pos))
  editor.view.dispatch(tr)
  return true
}

/** Sletter en blokk. Er den den eneste, står et tomt avsnitt igjen. */
export function slett(editor: Editor, id: string, iHistorikken = true): boolean {
  const b = finnBlokk(editor, id)
  if (!b) return false
  const { doc, schema } = editor.state
  const $pos = doc.resolve(b.pos)
  const tr = editor.state.tr
  if ($pos.parent.childCount > ($pos.parent === doc ? 2 : 1)) tr.delete(b.pos, b.pos + b.node.nodeSize)
  else if ($pos.parent === doc) tr.replaceWith(b.pos, b.pos + b.node.nodeSize, schema.nodes.paragraph.create())
  // Det siste bildet i et galleri, eller det siste avsnittet i et sitat: hele blokken går.
  else tr.delete($pos.before(), $pos.after())
  if (!tr.docChanged) return false
  if (!iHistorikken) tr.setMeta('addToHistory', false)
  editor.view.dispatch(tr)
  return true
}

/** Flytter en blokk på toppnivå til plassen `til` blant blokkene. */
export function flyttTil(editor: Editor, fra: number, til: number): boolean {
  const topp = toppblokker(editor)
  const b = topp[fra]
  if (!b || til < 0 || til > topp.length || til === fra || til === fra + 1) return false
  const maal = til === topp.length ? topp[til - 1].pos + topp[til - 1].node.nodeSize : topp[til].pos
  const tr = editor.state.tr.delete(b.pos, b.pos + b.node.nodeSize)
  const ny = tr.mapping.map(maal)
  tr.insert(ny, b.node)
  tr.setSelection(b.node.isTextblock ? TextSelection.near(tr.doc.resolve(ny + 1)) : NodeSelection.create(tr.doc, ny))
  editor.view.dispatch(tr.scrollIntoView())
  return true
}

/** Flytter en blokk til etter en annen. */
export function flytt(editor: Editor, id: string, etter: string): boolean {
  const topp = toppblokker(editor)
  const fra = topp.findIndex((x) => x.node.attrs.blokkId === id)
  if (fra < 0) return false
  const til = etter === 'start' ? 0 : etter === 'slutt' ? topp.length : topp.findIndex((x) => x.node.attrs.blokkId === etter) + 1
  if (til === 0 && etter !== 'start') return false
  flyttTil(editor, fra, til)
  return true
}

/** Flytter blokken markøren står i, ett hakk opp (-1) eller ned (1). */
export function flyttValgt(editor: Editor, retning: -1 | 1): boolean {
  const b = valgtBlokk(editor)
  if (!b) return false
  return flyttTil(editor, b.indeks, retning < 0 ? b.indeks - 1 : b.indeks + 2)
}

/** Bytter hele innholdet, og tittelen når den er gitt. */
export function erstattAlt(editor: Editor, tittel: string | null, blokker: Blokk[]) {
  const naa = innholdet(editor)
  const dok = editor.schema.nodeFromJSON(tilDokument(tittel ?? naa.tittel, blokker, naa.tittelstil))
  const tr = editor.state.tr.replaceWith(0, editor.state.doc.content.size, dok.content)
  editor.view.dispatch(tr.setSelection(TextSelection.atStart(tr.doc)))
}

/** Endrer stilen på tittelen. `null` er temaet. Ett angresteg. */
export function settTittelstil(editor: Editor, endring: { justering?: Tittelstil['justering'] | null; storrelse?: number | null }) {
  const forste = editor.state.doc.firstChild!
  editor.view.dispatch(editor.state.tr.setNodeMarkup(0, undefined, { ...forste.attrs, ...endring }))
}

/** Setter tittelen. */
export function settTittel(editor: Editor, tittel: string) {
  const forste = editor.state.doc.firstChild!
  editor.view.dispatch(editor.state.tr.replaceWith(1, forste.nodeSize - 1, tittel ? editor.schema.text(tittel) : []))
}

/**
 * Setter en blokk inn der brukeren står: i stedet for et tomt avsnitt,
 * ellers etter blokken markøren står i. `pos` er et sted i dokumentet
 * (der noe ble sluppet), i stedet for markøren.
 */
export function settInnHer(editor: Editor, node: Node, pos: number | null = null): void {
  const { doc } = editor.state
  const topp = toppblokker(editor)
  let b: Plass | null
  if (pos === null) b = valgtBlokk(editor)
  else {
    const $pos = doc.resolve(Math.min(pos, doc.content.size))
    const start = $pos.depth ? $pos.before(1) : pos
    b = topp.find((x) => x.pos === start) ?? [...topp].reverse().find((x) => x.pos < start) ?? null
  }
  const ny = editor.schema.nodeFromJSON(node)
  const tr = editor.state.tr
  let sted: number
  if (!b) {
    sted = doc.firstChild!.nodeSize
    tr.insert(sted, ny)
  } else if (b.node.type.name === 'paragraph' && b.node.content.size === 0) {
    sted = b.pos
    tr.replaceWith(b.pos, b.pos + b.node.nodeSize, ny)
  } else {
    sted = b.pos + b.node.nodeSize
    tr.insert(sted, ny)
  }
  tr.setSelection(ny.isTextblock ? TextSelection.near(tr.doc.resolve(sted + 1)) : NodeSelection.create(tr.doc, sted))
  editor.view.dispatch(tr.scrollIntoView())
  editor.view.focus()
}

/** Treet for én node, for agentene og for visningen. */
export function blokkFra(node: PmNode): Blokk {
  return fraNode(node.toJSON() as Node)
}
