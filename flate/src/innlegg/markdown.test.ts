import { describe, expect, it } from 'vitest'
import { fraMarkdown, tekstTilHtml, tilMarkdown } from './markdown'
import { fraHtml, tilHtml } from './rik'

describe('markdown fra agentene', () => {
  it('fet, kursiv og lenker', () => {
    expect(tekstTilHtml('Vanlig **fet** og *kursiv* og _også kursiv_.')).toBe('Vanlig <strong>fet</strong> og <em>kursiv</em> og <em>også kursiv</em>.')
    expect(tekstTilHtml('Se [kode15.no](https://kode15.no/a?b=1&c=2) nå')).toBe('Se <a href="https://kode15.no/a?b=1&amp;c=2">kode15.no</a> nå')
    expect(tekstTilHtml('[**fet lenke**](https://kode15.no/a_b_c)')).toBe('<a href="https://kode15.no/a_b_c"><strong>fet lenke</strong></a>')
    expect(tekstTilHtml('2 * 3 * 4 og a < b & c')).toBe('2 * 3 * 4 og a &lt; b &amp; c')
    expect(tekstTilHtml('fil_navn_her og snake_case')).toBe('fil_navn_her og snake_case')
  })

  it('det som skrives, kan editoren lese', () => {
    const html = tekstTilHtml('En **fet [lenke](https://kode15.no) her** og *kursiv*.')
    expect(tilHtml(fraHtml(html))).toBe('En <strong>fet </strong><a href="https://kode15.no"><strong>lenke</strong></a><strong> her</strong> og <em>kursiv</em>.')
  })

  it('blokkene: avsnitt, overskrifter og sitat', () => {
    const b = fraMarkdown('# Tittel som h1\n\n## Overskrift\n\nFørste linje\nandre linje.\n\n### Under\n\n> Sitat en\n>\n> Sitat to\n> — Jørn W\n\n\n\nSiste.')
    expect(b.map((x) => x.name)).toEqual(['core/heading', 'core/heading', 'core/paragraph', 'core/heading', 'core/quote', 'core/paragraph'])
    expect(b[0].name === 'core/heading' && b[0].attributes.level).toBe(2)
    expect(b[2].name === 'core/paragraph' && b[2].attributes.content).toBe('Første linje andre linje.')
    expect(b[3].name === 'core/heading' && b[3].attributes.level).toBe(3)
    const sitat = b[4]
    if (sitat.name !== 'core/quote') throw new Error('ikke et sitat')
    expect(sitat.innerBlocks.map((a) => a.attributes.content)).toEqual(['Sitat en', 'Sitat to'])
    expect(sitat.attributes.citation).toBe('Jørn W')
    expect(new Set(b.map((x) => x.id)).size).toBe(6)
  })

  it('innlegget slik agenten leser det, kan skrives tilbake', () => {
    const b = fraMarkdown('## Overskrift\n\nTekst med **fet** og [lenke](https://kode15.no).\n\n> Sitat\n> — Kilde')
    const lest = tilMarkdown(b)
    expect(lest).toContain(`[${b[0].id}] ## Overskrift`)
    expect(lest).toContain(`[${b[1].id}] Tekst med **fet** og [lenke](https://kode15.no).`)
    const utenId = lest.replace(/^\[[a-z0-9]+\] /gm, '')
    expect(fraMarkdown(utenId).map((x) => ({ ...x, id: '', ...('innerBlocks' in x ? { innerBlocks: x.innerBlocks.map((a) => ({ ...a, id: '' })) } : {}) }))).toEqual(
      b.map((x) => ({ ...x, id: '', ...('innerBlocks' in x ? { innerBlocks: x.innerBlocks.map((a) => ({ ...a, id: '' })) } : {}) })),
    )
  })
})
