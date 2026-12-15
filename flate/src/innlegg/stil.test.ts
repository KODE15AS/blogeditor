import { describe, expect, it } from 'vitest'
import { fraMarkupstil, gjeldende, stilattributt, tilMarkupstil } from './stil'

describe('stil for innlegget', () => {
  const stil = { '--editor-storrelse': '18', '--editor-linjehoyde': '1.8', '--editor-farge-tekst': '#233038', '--editor-farge-overskrift': '#BBAD9A', '--editor-vekt-overskrift': '700' }

  it('skrives på blokkene og leses tilbake', () => {
    const m = tilMarkupstil(stil)
    expect(m).toEqual({ tekst: { fontSize: '18px', lineHeight: '1.8', color: '#233038' }, overskrift: { color: '#bbad9a', fontWeight: '700' } })
    expect(fraMarkupstil(m)).toEqual({ ...stil, '--editor-farge-overskrift': '#bbad9a' })
  })

  it('det som er likt temaet, og det som ikke er gyldig, gjelder ikke', () => {
    expect(gjeldende({ '--editor-storrelse': '16', '--editor-linjehoyde': '9', '--editor-farge-tekst': 'red', '--ukjent': '1', '--editor-vekt-overskrift': '700' })).toEqual({ '--editor-vekt-overskrift': '700' })
    expect(stilattributt({})).toBe('')
    expect(stilattributt({ '--editor-storrelse': '18' })).toBe('--editor-storrelse: 18px')
    expect(tilMarkupstil({})).toEqual({})
  })

  it('en stil Blogeditor ikke kan skrive tilbake uendret, kjennes ikke', () => {
    expect(fraMarkupstil({ tekst: { fontSize: '1.2em' } })).toBeNull()
    expect(fraMarkupstil({ tekst: { fontSize: '40px' } })).toBeNull()
    expect(fraMarkupstil({ overskrift: { fontWeight: '900' } })).toBeNull()
    expect(fraMarkupstil({})).toEqual({})
  })
})
