// Dokumentet i editoren: nodene og merkene (TipTap). Tekst og bilder er
// i det samme dokumentet, med én angrehistorikk.
//
// Skjemaet har bare det blokktreet kan lagre (adapter.ts): det som ikke
// kan lagres, kan heller ikke skrives eller limes inn.
import { Extension, Node, mergeAttributes, type Extensions } from '@tiptap/core'
import Blockquote from '@tiptap/extension-blockquote'
import Bold from '@tiptap/extension-bold'
import Document from '@tiptap/extension-document'
import HardBreak from '@tiptap/extension-hard-break'
import Heading from '@tiptap/extension-heading'
import Italic from '@tiptap/extension-italic'
import Link from '@tiptap/extension-link'
import Paragraph from '@tiptap/extension-paragraph'
import Text from '@tiptap/extension-text'
import { Plugin, PluginKey, type Transaction } from '@tiptap/pm/state'
import { nyId } from './tre'

/** Nodene som er blokker i treet, og som har en id. */
export const BLOKKER = ['paragraph', 'heading', 'blockquote', 'bilde', 'galleri']

const Dokument = Document.extend({ content: 'tittel block+' })

/** Tittelen på innlegget: første node, ren tekst. */
const Tittel = Node.create({
  name: 'tittel',
  content: 'text*',
  marks: '',
  defining: true,
  isolating: true,
  addAttributes() {
    return {
      justering: { default: null, renderHTML: (a) => (a.justering ? { style: `text-align: ${a.justering}` } : {}) },
      storrelse: { default: null, renderHTML: (a) => (a.storrelse ? { style: `font-size: ${a.storrelse}px` } : {}) },
    }
  },
  parseHTML: () => [{ tag: 'h1[data-tittel]' }],
  renderHTML: ({ HTMLAttributes }) => ['h1', mergeAttributes({ 'data-tittel': '', class: 'tittel' }, HTMLAttributes), 0],
  addKeyboardShortcuts() {
    return {
      // Enter i tittelen går til teksten. Tittelen er én linje.
      Enter: ({ editor }) => {
        const { $from } = editor.state.selection
        if ($from.parent.type.name !== 'tittel') return false
        return editor.commands.focus($from.after() + 1)
      },
    }
  },
})

const Overskrift = Heading.extend({
  parseHTML() {
    // En h1 som limes inn, blir en h2: h1 er tittelen på innlegget.
    return [1, 2, 3, 4, 5, 6].map((nivaa) => ({ tag: `h${nivaa}`, attrs: { level: Math.max(2, nivaa) } }))
  },
}).configure({ levels: [2, 3, 4, 1, 5, 6] })

const Sitat = Blockquote.extend({
  content: 'paragraph+',
  defining: true,
  addAttributes() {
    return {
      /** Kilden til sitatet, som HTML. */
      citation: { default: '', parseHTML: (el) => el.querySelector(':scope > cite')?.innerHTML ?? '', renderHTML: () => ({}) },
    }
  },
  renderHTML({ node, HTMLAttributes }) {
    const kilde = String(node.attrs.citation ?? '').replace(/<[^>]*>/g, '')
    return ['blockquote', mergeAttributes(HTMLAttributes, kilde ? { 'data-kilde': kilde } : {}), 0]
  },
})

function stil(a: Record<string, unknown>): string {
  const ut: string[] = []
  if (a.aspectRatio) ut.push(`aspect-ratio:${a.aspectRatio}`)
  if (a.scale) ut.push(`object-fit:${a.scale}`)
  if (a.width) ut.push(`width:${a.width}`)
  return ut.join(';')
}

const tekstattributt = (navn: string, data: string, standard: unknown = null) => ({
  [navn]: { default: standard, parseHTML: (el: HTMLElement) => el.getAttribute(data) ?? standard, renderHTML: (a: Record<string, unknown>) => (a[navn] === null || a[navn] === '' ? {} : { [data]: String(a[navn]) }) },
})

/** Et bilde. Innholdet i noden er bildeteksten. */
const Bilde = Node.create({
  name: 'bilde',
  group: 'block',
  content: 'inline*',
  draggable: true,
  isolating: true,
  defining: true,
  addAttributes() {
    return {
      mediaId: { default: null, parseHTML: (el) => Number(el.getAttribute('data-media')) || null, renderHTML: (a) => (a.mediaId ? { 'data-media': String(a.mediaId) } : {}) },
      ...tekstattributt('url', 'data-url', ''),
      ...tekstattributt('alt', 'data-alt', ''),
      ...tekstattributt('align', 'data-align'),
      ...tekstattributt('sizeSlug', 'data-storrelse'),
      ...tekstattributt('width', 'data-bredde'),
      ...tekstattributt('height', 'data-hoyde'),
      ...tekstattributt('aspectRatio', 'data-utsnitt'),
      ...tekstattributt('scale', 'data-tilpasning'),
      ...tekstattributt('linkDestination', 'data-lenke'),
    }
  },
  parseHTML: () => [{ tag: 'figure[data-bilde]', contentElement: 'figcaption' }],
  renderHTML({ node, HTMLAttributes }) {
    const a = node.attrs
    return [
      'figure',
      mergeAttributes(HTMLAttributes, { 'data-bilde': '' }),
      ['img', { src: a.url, alt: a.alt, draggable: 'false', contenteditable: 'false', ...(stil(a) ? { style: stil(a) } : {}) }],
      ['figcaption', 0],
    ]
  },
})

/** Et galleri: bilder ved siden av hverandre. */
const Galleri = Node.create({
  name: 'galleri',
  group: 'block',
  content: 'bilde+',
  draggable: true,
  isolating: true,
  defining: true,
  addAttributes() {
    return {
      columns: { default: null, parseHTML: (el) => Number(el.getAttribute('data-kolonner')) || null, renderHTML: (a) => (a.columns ? { 'data-kolonner': String(a.columns) } : {}) },
      ...tekstattributt('caption', 'data-tekst', ''),
      imageCrop: { default: null, parseHTML: (el) => (el.getAttribute('data-beskjaer') === 'nei' ? false : null), renderHTML: (a) => (a.imageCrop === false ? { 'data-beskjaer': 'nei' } : {}) },
      ...tekstattributt('linkTo', 'data-lenke'),
      ...tekstattributt('align', 'data-align'),
    }
  },
  parseHTML: () => [{ tag: 'figure[data-galleri]', contentElement: 'div' }],
  renderHTML({ node, HTMLAttributes }) {
    const antall = node.attrs.columns ?? Math.min(3, node.childCount)
    const tekst = String(node.attrs.caption ?? '').replace(/<[^>]*>/g, '')
    return [
      'figure',
      mergeAttributes(HTMLAttributes, { 'data-galleri': '', style: `--kolonner:${antall}` }),
      ['div', { class: 'galleri-bilder' }, 0],
      ...(tekst ? [['figcaption', { class: 'galleri-tekst', contenteditable: 'false' }, tekst]] : []),
    ] as never
  },
})

/** Lenken har bare det treet lagrer: adressen, og om den åpnes i ny fane. */
const Lenke = Link.extend({
  inclusive: false,
  addAttributes() {
    return {
      href: { default: '' },
      target: { default: null },
      rel: { default: null },
    }
  },
  renderHTML({ HTMLAttributes }) {
    return ['a', mergeAttributes({ href: HTMLAttributes.href }, HTMLAttributes.target ? { target: HTMLAttributes.target } : {}, HTMLAttributes.rel ? { rel: HTMLAttributes.rel } : {}), 0]
  },
}).configure({ openOnClick: false, autolink: true, linkOnPaste: true, HTMLAttributes: { target: null, rel: null } })

const JUSTERINGER = ['left', 'center', 'right']

/**
 * Det blokkene har felles: id-en, og tekstjusteringen for avsnitt og
 * overskrifter. En blokk uten id, eller med samme id som en tidligere
 * (delt, limt inn eller kopiert), får en ny.
 */
const Blokkattributter = Extension.create({
  name: 'blokkattributter',
  addGlobalAttributes() {
    return [
      {
        types: BLOKKER,
        attributes: {
          blokkId: { default: null, keepOnSplit: false, parseHTML: (el) => el.getAttribute('data-blokk'), renderHTML: (a) => (a.blokkId ? { 'data-blokk': a.blokkId } : {}) },
        },
      },
      {
        types: ['paragraph', 'heading'],
        attributes: {
          textAlign: {
            default: null,
            parseHTML: (el) => (JUSTERINGER.includes(el.style.textAlign) ? el.style.textAlign : null),
            renderHTML: (a) => (a.textAlign ? { style: `text-align:${a.textAlign}` } : {}),
          },
        },
      },
    ]
  },
  addProseMirrorPlugins() {
    return [
      new Plugin({
        key: new PluginKey('blokkId'),
        appendTransaction(transaksjoner, _for, etter) {
          if (!transaksjoner.some((t) => t.docChanged)) return null
          const sett = new Set<string>()
          let tr: Transaction | null = null
          etter.doc.descendants((node, pos) => {
            if (!BLOKKER.includes(node.type.name)) return node.type.name !== 'tittel'
            const id = node.attrs.blokkId as string | null
            if (!id || sett.has(id)) {
              const ny = nyId()
              sett.add(ny)
              tr = (tr ?? etter.tr).setNodeMarkup(pos, undefined, { ...node.attrs, blokkId: ny })
            } else sett.add(id)
            // Bildeteksten og teksten i et avsnitt har ingen blokker.
            return node.type.name === 'galleri' || node.type.name === 'blockquote'
          })
          return tr
        },
      }),
    ]
  },
})

/** Utvidelsene som utgjør skjemaet. Editoren legger til oppførsel (editor.ts). */
export const skjema: Extensions = [Dokument, Tittel, Paragraph, Overskrift, Sitat, Bilde, Galleri, Text, HardBreak, Bold, Italic, Lenke, Blokkattributter]
