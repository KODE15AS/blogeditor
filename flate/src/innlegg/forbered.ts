// Et bilde skribenten laster opp, gjøres klart i nettleseren før det
// sendes: snudd etter kameraet, høyst 2560 piksler på den lengste siden,
// og kodet på nytt, så EXIF, også posisjonen, aldri forlater maskinen.
// 2560 er den samme grensen som WordPress bruker. Mindre størrelser lager
// WordPress selv, som WebP (wordpress/kode15-webp.php).

export const MAKS_SIDE = 2560
const KVALITET = 0.85

/** Bildet slik det lastes opp. Kan nettleseren ikke lese det, får WordPress originalen. */
export async function forbered(fil: File): Promise<File> {
  if (fil.type !== 'image/jpeg' && fil.type !== 'image/png') return fil
  let bilde: ImageBitmap | null = null
  try {
    bilde = await createImageBitmap(fil, { imageOrientation: 'from-image' })
    const skala = Math.min(1, MAKS_SIDE / Math.max(bilde.width, bilde.height))
    // En PNG har sjelden EXIF, og et skjermbilde blir ofte større av å kodes på nytt.
    if (fil.type === 'image/png' && skala === 1) return fil
    const b = Math.max(1, Math.round(bilde.width * skala))
    const h = Math.max(1, Math.round(bilde.height * skala))
    const skalert = skala < 1 ? await createImageBitmap(bilde, { resizeWidth: b, resizeHeight: h, resizeQuality: 'high' }) : bilde
    const lerret = new OffscreenCanvas(b, h)
    lerret.getContext('2d')!.drawImage(skalert, 0, 0)
    if (skalert !== bilde) skalert.close()
    const blob = await lerret.convertToBlob({ type: fil.type, quality: KVALITET })
    return new File([blob], fil.name, { type: fil.type, lastModified: fil.lastModified })
  } catch {
    return fil
  } finally {
    bilde?.close()
  }
}
