// Småting dialogene deler: tid, kostnad og en enkel visning av Markdown.

const MND = ['jan.', 'feb.', 'mars', 'apr.', 'mai', 'juni', 'juli', 'aug.', 'sep.', 'okt.', 'nov.', 'des.']

const to = (n: number) => String(n).padStart(2, '0')

/** «i dag 14:32», «i går 09:10» eller «3. des. 14:32». */
export function naar(ms: number): string {
  if (!ms) return ''
  const d = new Date(ms)
  const midnatt = new Date()
  midnatt.setHours(0, 0, 0, 0)
  const dager = Math.round((midnatt.getTime() - new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime()) / 86_400_000)
  const klokke = `${to(d.getHours())}:${to(d.getMinutes())}`
  if (dager === 0) return `i dag ${klokke}`
  if (dager === 1) return `i går ${klokke}`
  const aar = d.getFullYear() === midnatt.getFullYear() ? '' : ` ${d.getFullYear()}`
  return `${d.getDate()}. ${MND[d.getMonth()]}${aar} ${klokke}`
}

/** «Jørn Watvedt» av «Jørn Watvedt <jorn@kode15.no>». Adressen når navnet mangler. */
export function navnFra(fra: string): string {
  const navn = fra.replace(/<[^>]*>/g, '').replace(/^["'\s]+|["'\s]+$/g, '')
  return navn || fra.replace(/[<>]/g, '').trim() || 'ukjent avsender'
}

/** ÅÅÅÅ-MM-DD skrevet som «5. des. 2026». */
export function dato(iso: string): string {
  const [aar, mnd, dag] = iso.split('-').map(Number)
  return aar && mnd && dag ? `${dag}. ${MND[mnd - 1]} ${aar}` : iso
}

/** Kostnaden i dollar, med to desimaler. */
export function kostnad(dollar: number): string {
  if (!dollar) return '$0'
  return dollar < 0.005 ? 'under $0,01' : `$${dollar.toFixed(2).replace('.', ',')}`
}

const trygg = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')

function iLinjen(s: string): string {
  return trygg(s)
    .replace(/`([^`]+)`/g, '<code>$1</code>')
    .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
    .replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, '$1')
}

/**
 * Markdown slik Σ-ene er skrevet: overskrifter, punkter, avsnitt, kode
 * og fet skrift. Alt annet vises som tekst. Teksten gjøres trygg før
 * den blir HTML.
 */
export function markdown(tekst: string): string {
  const ut: string[] = []
  let liste = false
  let kode = false
  // Det forrige som ble skrevet, var et avsnitt som kan fortsette.
  let forrige = ''
  const lukkListe = () => {
    if (liste) ut.push('</ul>')
    liste = false
  }
  for (const linje of tekst.replace(/<!--[\s\S]*?-->/g, '').split('\n')) {
    if (linje.trim().startsWith('```')) {
      lukkListe()
      forrige = ''
      ut.push(kode ? '</pre>' : '<pre>')
      kode = !kode
      continue
    }
    if (kode) {
      ut.push(trygg(linje))
      continue
    }
    const overskrift = /^(#{1,4})\s+(.*)$/.exec(linje)
    const punkt = /^(\s*)(?:[-*]|\d+\.)\s+(.*)$/.exec(linje)
    if (overskrift) {
      lukkListe()
      const nivaa = Math.min(overskrift[1].length + 2, 5)
      ut.push(`<h${nivaa}>${iLinjen(overskrift[2])}</h${nivaa}>`)
    } else if (punkt) {
      if (!liste) ut.push('<ul>')
      liste = true
      ut.push(`<li${punkt[1].length >= 2 ? ' class="inn"' : ''}>${iLinjen(punkt[2])}</li>`)
    } else if (!linje.trim()) {
      lukkListe()
    } else if (liste && /^\s+\S/.test(linje)) {
      // En linje som fortsetter punktet over.
      ut[ut.length - 1] = ut[ut.length - 1].replace(/<\/li>$/, ` ${iLinjen(linje.trim())}</li>`)
    } else if (!liste && forrige === 'avsnitt') {
      // En linje som fortsetter avsnittet over.
      ut[ut.length - 1] = ut[ut.length - 1].replace(/<\/p>$/, ` ${iLinjen(linje.trim())}</p>`)
      continue
    } else {
      lukkListe()
      ut.push(`<p>${iLinjen(linje)}</p>`)
      forrige = 'avsnitt'
      continue
    }
    forrige = ''
  }
  lukkListe()
  if (kode) ut.push('</pre>')
  return ut.join('\n')
}
