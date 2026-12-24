import { describe, expect, it } from 'vitest'
import { navnFra } from './tekst'

describe('navnFra', () => {
  it('gir navnet når brevet har et', () => {
    expect(navnFra('Jørn Watvedt <jorn@kode15.no>')).toBe('Jørn Watvedt')
    expect(navnFra('"Watvedt, Jørn" <jorn@kode15.no>')).toBe('Watvedt, Jørn')
  })
  it('gir adressen når navnet mangler', () => {
    expect(navnFra('<jorn@kode15.no>')).toBe('jorn@kode15.no')
    expect(navnFra('jorn@kode15.no')).toBe('jorn@kode15.no')
  })
  it('sier fra når avsenderen mangler', () => {
    expect(navnFra('')).toBe('ukjent avsender')
    expect(navnFra(' <> ')).toBe('ukjent avsender')
  })
})
