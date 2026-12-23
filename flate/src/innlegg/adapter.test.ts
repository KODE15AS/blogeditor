import { getSchema } from '@tiptap/core'
import { Node as PmNode } from '@tiptap/pm/model'
import { describe, expect, it } from 'vitest'
import { fraDokument, tilDokument, ukjentTekst, utenTommeSist } from './adapter'
import fasit from './fasit-wp72.json'
import { lesMarkup, skrivMarkup } from './markup'
import { fraHtml, tilHtml } from './rik'
import { skjema } from './skjema'

const f = fasit as Record<string, { markup: string }>
const KJENTE = [
  'p', 'p_tom', 'p_style_center', 'h2', 'h3', 'img', 'img_caption', 'img_left', 'img_center', 'img_right', 'img_wide', 'img_full',
  'img_width', 'img_width_left', 'img_wh', 'img_aspect', 'img_aspect_width', 'img_ekstern', 'img_full_size', 'quote', 'quote_uten', 'gallery', 'gallery_3',
]
const pm = getSchema(skjema)

describe('adapteren', () => {
  for (const n of KJENTE) {
    it(`${n}: tre til dokument og tilbake er uendret`, () => {
      const tre = lesMarkup(f[n].markup).blokker!
      const dok = tilDokument('Tittel', tre)
      // Dokumentet følger skjemaet til editoren.
      PmNode.fromJSON(pm, dok).check()
      const tilbake = fraDokument(dok)
      expect(tilbake.tittel).toBe('Tittel')
      expect(tilbake.blokker).toEqual(tre)
    })
  }

  it('et helt innlegg: markup, tre, dokument, editorens egen JSON, tre og markup', () => {
    // «>» skriver WordPress rått i tekst, editoren likeså.
    const innlegg = KJENTE.map((n) => f[n].markup).join('\n\n')
    const tre = lesMarkup(innlegg).blokker!
    // Gjennom ProseMirror, slik editoren gjør det.
    const dok = PmNode.fromJSON(pm, tilDokument('En tittel', tre)).toJSON()
    expect(skrivMarkup(fraDokument(dok).blokker)).toBe(innlegg)
  })

  it('stilen på tittelen går gjennom editoren, og det som ikke er satt, følger temaet', () => {
    const dok = PmNode.fromJSON(pm, tilDokument('T', [], { justering: 'center', storrelse: 56 })).toJSON()
    expect(fraDokument(dok).tittelstil).toEqual({ justering: 'center', storrelse: 56 })
    expect(fraDokument(PmNode.fromJSON(pm, tilDokument('T', [])).toJSON()).tittelstil).toEqual({})
  })

  it('et tomt innlegg får et avsnitt å skrive i, som ikke lagres', () => {
    const dok = tilDokument('', [])
    PmNode.fromJSON(pm, dok).check()
    const { tittel, blokker } = fraDokument(PmNode.fromJSON(pm, dok).toJSON())
    expect(tittel).toBe('')
    expect(blokker).toHaveLength(1)
    expect(utenTommeSist(blokker)).toEqual([])
  })
})

describe('rik tekst', () => {
  const FAST = [
    'Ren tekst',
    'a <strong>b</strong> c',
    '<a href="https://kode15.no/a?b=1&amp;c=2">lenke</a>',
    '<a href="https://kode15.no/" target="_blank" rel="noreferrer noopener">ny fane</a>',
    '<a href="https://kode15.no/">a <strong>b <em>c</em></strong> d</a>',
    '<strong>x </strong><a href="/y"><strong>y</strong></a><strong> z</strong>',
    'linje<br>ny linje &lt;tag> &amp; «sitat»',
    '<strong>fet<br>videre</strong>',
  ]
  for (const html of FAST) {
    it(`uendret: ${html}`, () => {
      expect(tilHtml(fraHtml(html))).toBe(html)
    })
  }

  it('<b> og <i> blir <strong> og <em>, og nabotekster slås sammen', () => {
    expect(tilHtml(fraHtml('<b>a</b><b>b</b> <i>c</i>'))).toBe('<strong>ab</strong> <em>c</em>')
    expect(fraHtml('<b>a</b><b>b</b>')).toHaveLength(1)
  })

  it('det editoren ikke kjenner, meldes', () => {
    const tre = lesMarkup('<!-- wp:paragraph -->\n<p>med <code>kode</code> og <mark>merke</mark></p>\n<!-- /wp:paragraph -->').blokker!
    expect(ukjentTekst(tre)).toEqual(['Teksten har <code>, som Blogeditor ikke kjenner'])
    expect(ukjentTekst(lesMarkup(f.p.markup).blokker!)).toEqual([])
  })
})
