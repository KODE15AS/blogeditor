import { mount } from 'svelte'
import './stil.css'
import App from './App.svelte'

// Økten fra Kontakter er ute (utlogget, eller Blogeditor er startet på
// nytt). Et kall kan ikke følge innloggingen, men siden kan: den går
// gjennom Kontakter, som oftest uten at noe vises, og kommer tilbake hit.
const hent = window.fetch.bind(window)
let lasterPaaNytt = false
window.fetch = async (...args) => {
  const svar = await hent(...args)
  if (svar.status === 401 && !lasterPaaNytt && svar.url.startsWith(location.origin + '/api/')) {
    lasterPaaNytt = true
    location.reload()
  }
  return svar
}

export default mount(App, { target: document.getElementById('app')! })
