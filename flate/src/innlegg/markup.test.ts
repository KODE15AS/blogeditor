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

/** Stilen som er overstyrt for innlegget, på avsnitt og overskrifter. */
const MED_STIL = ['p_stil', 'p_stil_center', 'p_stil_storrelse', 'p_stil_linje', 'p_stil_farge', 'h2_stil', 'h3_stil_center', 'h2_stil_vekt', 'h2_stil_farge']

describe('stil for innlegget', () => {
  for (const n of MED_STIL) {
    it(`${n}: markup til tre og stil, og tilbake, er uendret`, () => {
      expect(f[n].gyldig, n).toBe(true)
      const lest = lesMarkup(f[n].markup)
      expect(lest.ukjent).toEqual([])
      if (!lest.blokker) throw new Error('ikke lest')
      expect(Object.keys(lest.stil)).toHaveLength(1)
      expect(skrivMarkup(lest.blokker, lest.stil)).toBe(f[n].markup)
    })
  }

  it('stilen gjelder alle avsnittene og overskriftene, men ikke sitatene', () => {
    const lest = lesMarkup([f.p.markup, f.h2.markup, f.quote.markup, f.p_style_center.markup].join('\n\n'))
    if (!lest.blokker) throw new Error('ikke lest')
    expect(lest.stil).toEqual({})
    const stil = { tekst: { fontSize: '18px', lineHeight: '1.8', color: '#233038' }, overskrift: { fontWeight: '700', color: '#233038' } }
    const ut = skrivMarkup(lest.blokker, stil)
    expect(ut.match(/font-size:18px/g)).toHaveLength(2)
    expect(ut).toContain('<h2 class="wp-block-heading has-text-color" style="color:#233038;font-weight:700">')
    expect(ut).toContain('<p class="has-text-align-center has-text-color" style="color:#233038;font-size:18px;line-height:1.8">')
    const igjen = lesMarkup(ut)
    if (!igjen.blokker) throw new Error(igjen.ukjent.join(' '))
    expect(igjen.stil).toEqual(stil)
    expect(skrivMarkup(igjen.blokker)).toBe(skrivMarkup(lest.blokker))
  })

  it('ulik stil fra avsnitt til avsnitt åpnes ikke', () => {
    const lest = lesMarkup([f.p_stil.markup, f.p.markup].join('\n\n'))
    expect(lest.blokker).toBeNull()
    expect(lest.ukjent.join(' ')).toContain('ulik stil')
  })

  it('en stil WordPress ikke ville skrevet for attributtene, åpnes ikke', () => {
    const lest = lesMarkup(f.p_stil.markup.replace('font-size:18px', 'font-size:19px'))
    expect(lest.blokker).toBeNull()
  })
})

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
    expect(lesMarkup('')).toEqual({ blokker: [], ukjent: [], stil: {} })
    expect(skrivMarkup([])).toBe('')
  })
})
