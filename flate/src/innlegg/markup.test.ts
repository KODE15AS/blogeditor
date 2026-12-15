// Fasiten i fasit-wp72.json er skrevet av WordPress 7.2 selv
// (wp.blocks.serialize i blokkeditoren, hentet 15.12.2026 fra
// prøve-WordPress). Serialisereren skal skrive nøyaktig det samme.
import { describe, expect, it } from 'vitest'
import fasit from './fasit-wp72.json'
import { lesMarkup, skrivMarkup } from './markup'

const f = fasit as Record<string, { markup: string; gyldig: boolean }>

/** Blokkene Blogeditor selv lager. */
const KJENTE = [
  'p', 'p_tom', 'p_style_center', 'h2', 'h3', 'img', 'img_caption', 'img_left', 'img_center', 'img_right', 'img_wide', 'img_full',
  'img_width', 'img_width_left', 'img_wh', 'img_aspect', 'img_aspect_width', 'img_ekstern', 'img_full_size', 'quote', 'quote_uten', 'gallery', 'gallery_3',
]

describe('markup', () => {
  it('fasiten er gyldig i WordPress', () => {
    for (const n of KJENTE) expect(f[n].gyldig, n).toBe(true)
  })

  for (const n of KJENTE) {
    it(`${n}: markup til tre og tilbake er uendret`, () => {
      const lest = lesMarkup(f[n].markup)
      expect(lest.ukjent).toEqual([])
      expect(skrivMarkup(lest.blokker!)).toBe(f[n].markup)
    })
  }

  it('et helt innlegg går fram og tilbake uendret', () => {
    const innlegg = KJENTE.map((n) => f[n].markup).join('\n\n')
    const lest = lesMarkup(innlegg)
    expect(lest.blokker).toHaveLength(KJENTE.length)
    expect(skrivMarkup(lest.blokker!)).toBe(innlegg)
  })

  it('justering fra eldre WordPress leses, og skrives slik 7.2 skriver den', () => {
    const gammel =
      '<!-- wp:paragraph {"align":"center"} -->\n<p class="has-text-align-center">Midt</p>\n<!-- /wp:paragraph -->\n\n<!-- wp:heading {"textAlign":"center"} -->\n<h2 class="wp-block-heading has-text-align-center">T</h2>\n<!-- /wp:heading -->'
    // Det WordPress 7.2 selv gjør om den gamle markupen til.
    const ny =
      '<!-- wp:paragraph {"style":{"typography":{"textAlign":"center"}}} -->\n<p class="has-text-align-center">Midt</p>\n<!-- /wp:paragraph -->\n\n<!-- wp:heading {"style":{"typography":{"textAlign":"center"}}} -->\n<h2 class="wp-block-heading has-text-align-center">T</h2>\n<!-- /wp:heading -->'
    expect(skrivMarkup(lesMarkup(gammel).blokker!)).toBe(ny)
  })

  it('tegn som kan avslutte kommentaren, skrives som koder', () => {
    const lest = lesMarkup(f.img.markup)
    const b = lest.blokker![0]
    if (b.name !== 'core/image') throw new Error('ikke et bilde')
    b.attributes.sizeSlug = 'a--><b>&"'
    expect(skrivMarkup([b])).toContain('"sizeSlug":"a\\u002d\\u002d\\u003e\\u003cb\\u003e\\u0026\\u0022"')
  })

  it('hver blokk får sin egen id', () => {
    const lest = lesMarkup([f.gallery.markup, f.quote.markup].join('\n\n'))
    const ider = lest.blokker!.flatMap((b) => [b.id, ...('innerBlocks' in b ? b.innerBlocks.map((x) => x.id) : [])])
    expect(new Set(ider).size).toBe(ider.length)
    expect(ider).toHaveLength(6)
  })

  for (const [n, del] of [
    ['list', 'en liste'],
    ['skille', 'en skillelinje'],
    ['img_lenke', 'lenke'],
  ]) {
    it(`${n}: det Blogeditor ikke kjenner, åpnes ikke`, () => {
      const lest = lesMarkup(`${f.p.markup}\n\n${f[n].markup}`)
      expect(lest.blokker).toBeNull()
      expect(lest.ukjent.join(' ')).toContain(del)
    })
  }

  it('et ukjent attributt, en ukjent klasse og klassisk innhold åpnes ikke', () => {
    expect(lesMarkup('<!-- wp:paragraph {"dropCap":true} -->\n<p class="has-drop-cap">T</p>\n<!-- /wp:paragraph -->').blokker).toBeNull()
    expect(lesMarkup('<!-- wp:paragraph -->\n<p class="min-klasse">T</p>\n<!-- /wp:paragraph -->').blokker).toBeNull()
    expect(lesMarkup('<p>Skrevet i klassisk editor</p>').blokker).toBeNull()
  })

  it('et tomt innlegg er et tomt tre', () => {
    expect(lesMarkup('')).toEqual({ blokker: [], ukjent: [] })
    expect(skrivMarkup([])).toBe('')
  })
})
