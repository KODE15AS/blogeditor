// Formatet agentene leser og skriver innlegget i: enkel Markdown med en
// tom linje mellom blokkene. Det er beskrevet for agentene i
// tjener/src/mcp.rs (MARKDOWN), og de to må følge hverandre.
import { fraHtml, type Innhold } from './rik'
import { nyId, type Avsnitt, type Blokk } from './tre'

function attributt(s: string): string {
  return s.replace(/"/g, '&quot;').replace(/>/g, '&gt;')
}

/** Teksten i en blokk: **fet**, *kursiv* og [lenke](adresse) til HTML. */
export function tekstTilHtml(md: string): string {
  let s = md.replace(/&/g, '&amp;').replace(/</g, '&lt;')
  // Lenkene tas ut først, så stjerner i en adresse ikke leses som kursiv.
  const lenker: string[] = []
  s = s.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, tekst: string, adresse: string) => {
    lenker.push(`<a href="${attributt(adresse)}">${tekst}</a>`)
    return `\u0000${lenker.length - 1}\u0000`
  })
  s = s.replace(/\*\*([^*]+(?:\*(?!\*)[^*]+)*)\*\*/g, '<strong>$1</strong>')
  s = s.replace(/(^|[^*\w])\*([^*\s](?:[^*]*[^*\s])?)\*(?![*\w])/g, '$1<em>$2</em>')
  s = s.replace(/(^|[^\w])_([^_\s](?:[^_]*[^_\s])?)_(?![\w])/g, '$1<em>$2</em>')
  // Teksten i en lenke kan selv ha fet og kursiv.
  return s.replace(/\u0000(\d+)\u0000/g, (_, n: string) => lenker[Number(n)].replace(/>(.*)<\/a>$/, (_m, t: string) => `>${tekstTilHtml(t.replace(/&lt;/g, '<').replace(/&amp;/g, '&'))}</a>`))
}

function avsnitt(linjer: string[]): Avsnitt {
  return { id: nyId(), name: 'core/paragraph', attributes: { content: tekstTilHtml(linjer.map((l) => l.trim()).join(' ')) } }
}

/** Blokkene i teksten agenten har skrevet. */
export function fraMarkdown(md: string): Blokk[] {
  const ut: Blokk[] = []
  for (const bit of md.replace(/\r/g, '').split(/\n\s*\n/)) {
    const linjer = bit.split('\n').filter((l) => l.trim() !== '')
    if (!linjer.length) continue
    const overskrift = /^(#{1,6})\s+(.*)$/.exec(linjer[0])
    if (overskrift && linjer.length === 1) {
      // «# » er tittelen på innlegget. I innholdet blir den en h2.
      ut.push({ id: nyId(), name: 'core/heading', attributes: { content: tekstTilHtml(overskrift[2].replace(/\s+#+\s*$/, '').trim()), level: Math.min(4, Math.max(2, overskrift[1].length)) } })
    } else if (linjer.every((l) => l.trimStart().startsWith('>'))) {
      const inni = linjer.map((l) => l.trimStart().replace(/^>\s?/, ''))
      let kilde = ''
      const siste = /^(?:—|–|--|-)\s*(\S.*)$/.exec(inni[inni.length - 1].trim())
      if (siste && inni.length > 1) {
        kilde = tekstTilHtml(siste[1].trim())
        inni.pop()
      }
      // En tom «>»-linje skiller avsnittene i sitatet.
      const grupper: string[][] = [[]]
      for (const l of inni) {
        if (l.trim() === '') grupper.push([])
        else grupper[grupper.length - 1].push(l)
      }
      ut.push({ id: nyId(), name: 'core/quote', attributes: { citation: kilde }, innerBlocks: grupper.filter((g) => g.length).map(avsnitt) })
    } else {
      ut.push(avsnitt(linjer))
    }
  }
  return ut
}

/** HTML-en i en blokk som Markdown, for agentene. */
export function htmlTilTekst(html: string): string {
  let innhold: Innhold[]
  try {
    innhold = fraHtml(html)
  } catch {
    return html.replace(/<[^>]*>/g, '')
  }
  return innhold
    .map((n) => {
      if (n.type !== 'text') return ' '
      let t = n.text
      const merker = n.marks ?? []
      if (merker.some((m) => m.type === 'italic')) t = `*${t}*`
      if (merker.some((m) => m.type === 'bold')) t = `**${t}**`
      const lenke = merker.find((m) => m.type === 'link')
      if (lenke && lenke.type === 'link') t = `[${t}](${lenke.attrs.href})`
      return t
    })
    .join('')
}

/** Én blokk slik agenten leser den, uten id. */
export function blokkTilMarkdown(b: Blokk): string {
  switch (b.name) {
    case 'core/paragraph':
      return htmlTilTekst(b.attributes.content) || '(tomt avsnitt)'
    case 'core/heading':
      return `${'#'.repeat(Math.max(2, b.attributes.level))} ${htmlTilTekst(b.attributes.content)}`
    case 'core/quote': {
      const tekst = b.innerBlocks.map((a) => `> ${htmlTilTekst(a.attributes.content)}`).join('\n>\n')
      return b.attributes.citation ? `${tekst}\n> — ${htmlTilTekst(b.attributes.citation)}` : tekst
    }
    case 'core/image':
      return `(bilde${b.attributes.id ? ` #${b.attributes.id}` : ', lastes opp'}. alt: «${b.attributes.alt}». bildetekst: «${htmlTilTekst(b.attributes.caption)}»)`
    case 'core/gallery':
      return `(galleri med ${b.innerBlocks.length} bilder${b.innerBlocks.map((x) => `\n  [${x.id}] ${blokkTilMarkdown(x)}`).join('')})`
  }
}

/** Blokkene med id-ene, slik agenten leser innlegget. */
export function tilMarkdown(blokker: Blokk[]): string {
  return blokker.map((b) => `[${b.id}] ${blokkTilMarkdown(b)}`).join('\n\n')
}
