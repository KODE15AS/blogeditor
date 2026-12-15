// Rik tekst: mellom HTML-en WordPress skriver i en blokk (<strong>, <em>,
// <a> og <br>) og innholdet i en node i editoren (tekst med merker).
//
// Det editoren skriver, er alltid på samme form: lenken ytterst, så fet,
// så kursiv. Da gir den samme teksten den samme HTML-en hver gang.

export type Merke = { type: 'link'; attrs: { href: string; target: string | null; rel: string | null } } | { type: 'bold' } | { type: 'italic' }
export type Innhold = { type: 'text'; text: string; marks?: Merke[] } | { type: 'hardBreak' }

/** Det som står i HTML-en, og som editoren ikke kan vise. */
export class UkjentTekst extends Error {}

const REKKEFOLGE = ['link', 'bold', 'italic']

function sortert(merker: Merke[]): Merke[] {
  return [...merker].sort((a, b) => REKKEFOLGE.indexOf(a.type) - REKKEFOLGE.indexOf(b.type))
}

/** HTML til innhold. Kaster `UkjentTekst` for det editoren ikke kjenner. */
export function fraHtml(html: string): Innhold[] {
  if (!html) return []
  const dok = new DOMParser().parseFromString(`<body>${html}</body>`, 'text/html')
  const ut: Innhold[] = []
  const gaa = (node: Node, merker: Merke[]) => {
    for (const barn of Array.from(node.childNodes)) {
      if (barn.nodeType === 3) {
        const text = barn.nodeValue ?? ''
        if (!text) continue
        const forrige = ut[ut.length - 1]
        const m = sortert(merker)
        // To tekster etter hverandre med de samme merkene er én tekst.
        if (forrige && forrige.type === 'text' && JSON.stringify(forrige.marks ?? []) === JSON.stringify(m)) forrige.text += text
        else ut.push(m.length ? { type: 'text', text, marks: m } : { type: 'text', text })
        continue
      }
      if (barn.nodeType !== 1) throw new UkjentTekst('Teksten har noe Blogeditor ikke kjenner')
      const el = barn as Element
      const navn = el.tagName.toLowerCase()
      const bare = (tillatt: string[]) => {
        for (const a of Array.from(el.attributes)) if (!tillatt.includes(a.name)) throw new UkjentTekst(`Teksten har <${navn}> med «${a.name}», som Blogeditor ikke kjenner`)
      }
      const med = (m: Merke) => (merker.some((x) => x.type === m.type) ? merker : [...merker, m])
      if (navn === 'br') {
        bare([])
        ut.push({ type: 'hardBreak' })
      } else if (navn === 'strong' || navn === 'b') {
        bare([])
        gaa(el, med({ type: 'bold' }))
      } else if (navn === 'em' || navn === 'i') {
        bare([])
        gaa(el, med({ type: 'italic' }))
      } else if (navn === 'a') {
        bare(['href', 'target', 'rel'])
        gaa(el, med({ type: 'link', attrs: { href: el.getAttribute('href') ?? '', target: el.getAttribute('target'), rel: el.getAttribute('rel') } }))
      } else {
        throw new UkjentTekst(`Teksten har <${navn}>, som Blogeditor ikke kjenner`)
      }
    }
  }
  gaa(dok.body, [])
  return ut
}

function tekst(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;')
}

function attributt(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
}

function aapne(m: Merke): string {
  if (m.type === 'bold') return '<strong>'
  if (m.type === 'italic') return '<em>'
  const { href, target, rel } = m.attrs
  return `<a href="${attributt(href)}"${target ? ` target="${attributt(target)}"` : ''}${rel ? ` rel="${attributt(rel)}"` : ''}>`
}

function lukke(m: Merke): string {
  return m.type === 'bold' ? '</strong>' : m.type === 'italic' ? '</em>' : '</a>'
}

/** Innhold til HTML, slik WordPress skriver rik tekst. */
export function tilHtml(innhold: Innhold[] | undefined): string {
  let ut = ''
  let aapent: Merke[] = []
  const lukkTil = (n: number) => {
    while (aapent.length > n) ut += lukke(aapent.pop()!)
  }
  const liste = innhold ?? []
  const merkene = (n: Innhold | undefined): Merke[] => (n && n.type === 'text' ? sortert((n.marks ?? []).filter((m) => REKKEFOLGE.includes(m.type))) : [])
  for (const [i, node] of liste.entries()) {
    // Et linjeskift står inne i merkene som fortsetter på begge sider av
    // det, og utenfor de andre: «<a>lenke</a><br>» og «<strong>a<br>b</strong>».
    const etter = merkene(liste[i + 1]).map((m) => JSON.stringify(m))
    const merker = node.type === 'text' ? merkene(node) : aapent.filter((m) => etter.includes(JSON.stringify(m)))
    let felles = 0
    while (felles < aapent.length && felles < merker.length && JSON.stringify(aapent[felles]) === JSON.stringify(merker[felles])) felles += 1
    lukkTil(felles)
    for (const m of merker.slice(felles)) {
      ut += aapne(m)
      aapent.push(m)
    }
    ut += node.type === 'text' ? tekst(node.text) : '<br>'
  }
  lukkTil(0)
  return ut
}

/** Ren tekst til HTML for et felt uten formatering. */
export function fraRenTekst(s: string): string {
  return tekst(s)
}

/** Teksten i HTML-en, uten formatering. */
export function renTekst(html: string): string {
  if (!html) return ''
  const dok = new DOMParser().parseFromString(`<body>${html.replace(/<br\s*\/?>/g, '\n')}</body>`, 'text/html')
  return dok.body.textContent ?? ''
}
