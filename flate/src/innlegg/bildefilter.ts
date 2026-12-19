// Lys, kontrast, metning og filtre på et bilde. WordPress kan ikke gjøre
// dette, så nettleseren regner ut det nye bildet og laster det opp. Det
// samme CSS-filteret brukes i visningen og på lerretet, så det som vises,
// er det som lagres.
import type { Bildeendring, Media } from './wp'

export type Farge = {
  /** Prosent. 100 er uendret. */
  lys: number
  kontrast: number
  metning: number
  /** Et av `FILTRE`, som CSS. */
  filter: string
}

export const NOYTRAL: Farge = { lys: 100, kontrast: 100, metning: 100, filter: '' }

export const FILTRE = [
  { navn: 'Ingen', css: '' },
  { navn: 'Svart-hvitt', css: 'grayscale(1)' },
  { navn: 'Varm', css: 'sepia(0.25) saturate(1.15)' },
  { navn: 'Kald', css: 'hue-rotate(-12deg) saturate(0.9) brightness(1.03)' },
  { navn: 'Falmet', css: 'contrast(0.85) saturate(0.7) brightness(1.08)' },
]

export function erNoytral(f: Farge): boolean {
  return f.lys === 100 && f.kontrast === 100 && f.metning === 100 && !f.filter
}

export function cssFilter(f: Farge): string {
  const deler = [f.filter]
  if (f.lys !== 100) deler.push(`brightness(${f.lys}%)`)
  if (f.kontrast !== 100) deler.push(`contrast(${f.kontrast}%)`)
  if (f.metning !== 100) deler.push(`saturate(${f.metning}%)`)
  return deler.filter(Boolean).join(' ') || 'none'
}

/** Typen det nye bildet lagres som. Lerretet kan ikke skrive GIF eller AVIF. */
function filtype(url: string): { type: string; endelse: string } {
  const e = url.split('?')[0].split('.').pop()?.toLowerCase() ?? ''
  if (e === 'png') return { type: 'image/png', endelse: 'png' }
  if (e === 'webp') return { type: 'image/webp', endelse: 'webp' }
  return { type: 'image/jpeg', endelse: 'jpg' }
}

/**
 * Det nye bildet, som en fil klar til opplasting: speilvendt, rotert,
 * beskåret og med fargen, i den rekkefølgen WordPress også bruker.
 */
export async function regnUt(m: Media, e: Bildeendring, f: Farge): Promise<File> {
  const svar = await fetch(`/api/wp-bilde/${m.id}`)
  if (!svar.ok) throw new Error((await svar.json().catch(() => null))?.feil ?? `Fikk ikke hentet bildet (status ${svar.status}).`)
  const bilde = await createImageBitmap(await svar.blob())
  const b = bilde.width
  const h = bilde.height
  const paaSiden = e.roter % 180 !== 0
  const rb = paaSiden ? h : b
  const rh = paaSiden ? b : h
  const u = e.utsnitt ?? { x: 0, y: 0, bredde: 100, hoyde: 100 }
  const ux = Math.round((rb * u.x) / 100)
  const uy = Math.round((rh * u.y) / 100)
  const lerret = document.createElement('canvas')
  lerret.width = Math.max(1, Math.round((rb * u.bredde) / 100))
  lerret.height = Math.max(1, Math.round((rh * u.hoyde) / 100))
  const ctx = lerret.getContext('2d')
  if (!ctx || !('filter' in ctx)) throw new Error('Nettleseren kan ikke endre lys og farge. Prøv Chrome, Edge eller Firefox.')
  ctx.filter = cssFilter(f)
  ctx.translate(rb / 2 - ux, rh / 2 - uy)
  ctx.rotate((e.roter * Math.PI) / 180)
  ctx.scale(e.vannrett ? -1 : 1, e.loddrett ? -1 : 1)
  ctx.drawImage(bilde, -b / 2, -h / 2)
  bilde.close()
  const { type, endelse } = filtype(m.url)
  const blob = await new Promise<Blob | null>((ok) => lerret.toBlob(ok, type, 0.9))
  if (!blob) throw new Error('Nettleseren klarte ikke å lage det nye bildet.')
  const navn = (m.url.split('/').pop() ?? 'bilde').replace(/\.[^.]*$/, '')
  return new File([blob], `${navn}-redigert.${endelse}`, { type })
}
