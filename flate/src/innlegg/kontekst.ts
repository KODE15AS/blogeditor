// Blokken markøren står i, til knappene over skrivefeltet i samtalen.
// Står markøren i tekst, er knappen Tekst uthevet, og i et bilde knappen
// Bilde. Oppdraget fra den knappen gjelder da blokken (hugr/blankt-ui.py).
// Markøren blir stående når brukeren klikker i samtalen, og det gjør
// konteksten også.
import type { Editor } from '@tiptap/core'
import { iTittelen, valgtBilde, valgtBlokk } from './editor'

export type Kontekst = { slag: 'tekst' | 'bilde' | null; id: string; om: string }

const INGEN: Kontekst = { slag: null, id: '', om: '' }

const TEKST: Record<string, string> = { paragraph: 'avsnittet', heading: 'overskriften', blockquote: 'sitatet' }

function utdrag(tekst: string): string {
  const t = tekst.replace(/\s+/g, ' ').trim()
  return t.length > 60 ? `${t.slice(0, 59)}…` : t
}

export function kontekst(editor: Editor | null): Kontekst {
  if (!editor || editor.isDestroyed) return INGEN
  if (iTittelen(editor)) return { slag: 'tekst', id: 'tittel', om: 'tittelen på innlegget' }
  const bilde = valgtBilde(editor)
  if (bilde) {
    const alt = String(bilde.node.attrs.alt ?? '').trim()
    return { slag: 'bilde', id: String(bilde.node.attrs.blokkId), om: alt ? `bildet «${utdrag(alt)}»` : 'bildet' }
  }
  const b = valgtBlokk(editor)
  const hva = b && TEKST[b.node.type.name]
  if (!b || !hva) return INGEN
  const tekst = utdrag(b.node.textContent)
  return { slag: 'tekst', id: String(b.node.attrs.blokkId), om: tekst ? `${hva} «${tekst}»` : hva }
}

let sendt = ''
let venter: ReturnType<typeof setTimeout> | undefined

/** Melder konteksten til tjeneren når den er endret, litt etter at markøren står. */
export function meldKontekst(editor: Editor | null) {
  clearTimeout(venter)
  venter = setTimeout(() => {
    const k = kontekst(editor)
    const tekst = JSON.stringify(k)
    if (tekst === sendt) return
    sendt = tekst
    fetch('/api/kontekst', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: tekst }).catch(() => {
      sendt = ''
    })
  }, 250)
}
