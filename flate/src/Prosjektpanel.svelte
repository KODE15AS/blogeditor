<script lang="ts">
  // Det som skjer i Prosjektet utenom samtalen: containeren, det som
  // er endret i arbeidskopien, bildene agentene har tatt av websiden, og
  // filene brukeren har lastet opp til samtalene.
  import { onMount } from 'svelte'
  import { kall, storrelse, type Container, type Opplastet, type Tilstand } from './api'

  let { t, lukk }: { t: Tilstand; lukk: () => void } = $props()

  type ContainerSvar = { container: Container; byggelogg: string; logg: string }
  type Endringer = { status: string; diff: string; logg: string }
  type Bevis = { fil: string; navn: string; tid: string }

  let fane = $state<'container' | 'endringer' | 'bevis' | 'opplastet'>('container')
  let c = $state<ContainerSvar | null>(null)
  let e = $state<Endringer | null>(null)
  let b = $state<Bevis[] | null>(null)
  let o = $state<Opplastet[] | null>(null)

  const slag: Record<string, string> = { pdf: 'PDF', dokument: 'Dokument', bilde: 'Bilde', tekst: 'Tekst', annet: 'Annen fil' }
  /** «PDF · 935 kB · 11 sider · 2026-12-09 09:37» */
  const omFil = (f: Opplastet) =>
    [slag[f.slag] ?? f.slag, storrelse(f.bytes), f.sider ? `${f.sider} ${f.sider === 1 ? 'side' : 'sider'}` : '', f.tid].filter(Boolean).join(' · ')
  const adresse = (f: Opplastet, fil: string) => `/api/innboks/${f.id}/${encodeURIComponent(fil)}`
  let feil = $state('')

  const tekst: Record<string, string> = {
    ingen: 'Containeren er ikke startet.',
    bygger: 'Containeren bygges og startes.',
    kjorer: 'Containeren kjører.',
    stoppet: 'Containeren er stoppet.',
    feilet: 'Containeren lot seg ikke starte.',
  }

  async function les() {
    try {
      if (fane === 'container') c = await kall<ContainerSvar>('GET', '/api/container')
      else if (fane === 'endringer') e = await kall<Endringer>('GET', '/api/endringer')
      else if (fane === 'opplastet') o = await kall<Opplastet[]>('GET', '/api/innboks')
      else {
        const ny = await kall<Bevis[]>('GET', '/api/bevis')
        // Lista tegnes bare på nytt når den er endret, så bildene ikke blinker.
        if (JSON.stringify(ny) !== JSON.stringify(b)) b = ny
      }
      feil = ''
    } catch (x) {
      feil = (x as Error).message
    }
  }

  onMount(() => {
    les()
    const timer = setInterval(les, 4000)
    return () => clearInterval(timer)
  })

  async function handling(hva: 'start' | 'stopp' | 'behold' | 'slipp') {
    // Det som er i drift, har brukere. Da spørres det først.
    if (t.i_drift && hva === 'start' && !confirm('Prosjektet er i drift. Den nye containeren erstatter den som kjører. Vil du bygge og starte?')) return
    if (t.i_drift && hva === 'stopp' && !confirm('Prosjektet er i drift. Vil du stoppe tjenesten?')) return
    try {
      await kall('POST', '/api/container', { handling: hva })
    } catch (x) {
      feil = (x as Error).message
    }
    await les()
  }

  /** Setter henvisningen til fila inn i skrivefeltet, og viser samtalen. */
  async function settInn(f: Opplastet) {
    try {
      await kall('POST', `/api/innboks/${f.id}/sett-inn`)
      lukk()
    } catch (x) {
      feil = (x as Error).message
    }
  }

  async function slett(f: Opplastet) {
    if (!confirm(`Vil du slette «${f.navn}» fra Ravnkodr? Samtaler som viser til fila, finner den ikke etterpå.`)) return
    try {
      await kall('DELETE', `/api/innboks/${f.id}`)
    } catch (x) {
      feil = (x as Error).message
    }
    await les()
  }

  function klasse(linje: string): string {
    if (linje.startsWith('diff --git') || linje.startsWith('@@')) return 'hode'
    if (linje.startsWith('+') && !linje.startsWith('+++')) return 'pluss'
    if (linje.startsWith('-') && !linje.startsWith('---')) return 'minus'
    return ''
  }
</script>

<div class="slor" role="presentation" onclick={(x) => x.target === x.currentTarget && lukk()}>
  <div class="dialog bred" data-test="prosjektpanel">
    <div class="topp">
      <h2>{t.gruppe}/{t.repo}</h2>
      <button class="knapp" class:aktiv={fane === 'container'} onclick={() => ((fane = 'container'), les())} data-test="fane-container">Container</button>
      <button class="knapp" class:aktiv={fane === 'endringer'} onclick={() => ((fane = 'endringer'), les())} data-test="fane-endringer">Endringer</button>
      <button class="knapp" class:aktiv={fane === 'bevis'} onclick={() => ((fane = 'bevis'), les())} data-test="fane-bevis">Bevis</button>
      <button class="knapp" class:aktiv={fane === 'opplastet'} onclick={() => ((fane = 'opplastet'), les())} data-test="fane-opplastet">Opplastet</button>
      <span class="luft"></span>
      <button class="knapp" onclick={lukk}>Lukk</button>
    </div>
    {#if feil}<p class="feil">{feil}</p>{/if}

    {#if fane === 'container' && c}
      <p data-test="containertilstand">
        {tekst[c.container.tilstand] ?? c.container.tilstand}
        {#if c.container.melding}<span class="dempet">{c.container.melding}</span>{/if}
      </p>
      {#if t.selv}
        <p class="dempet">Dette er Ravnkodr selv. Den kan ikke bygge eller stoppe containeren den kjører i. Gjør det fra raven.</p>
      {:else if !c.container.compose}
        <p class="dempet">Prosjektet har ingen Compose-fil i roten av repoet, så containeren startes og stoppes fra terminalen.</p>
      {:else}
        <div class="handlinger">
          <button class="knapp" onclick={() => handling('start')} disabled={c.container.tilstand === 'bygger'} data-test="container-start">{t.i_drift ? 'Bygg og sett i drift' : 'Bygg og start'}</button>
          <button class="knapp" onclick={() => handling('stopp')} disabled={c.container.tilstand !== 'kjorer'} data-test="container-stopp">Stopp</button>
        </div>
      {/if}
      {#if t.i_drift}
        <p class="regel" data-test="regel">
          <strong>I drift.</strong> Containeren kjørte da Prosjektet ble åpnet. Ravnkodr lar den stå når du bytter Prosjekt.
        </p>
      {:else if c.container.tilstand === 'kjorer' && !t.selv}
        <label class="rad regel" data-test="regel">
          <input type="checkbox" checked={t.stoppes_ved_bytte} onchange={(x) => handling(x.currentTarget.checked ? 'slipp' : 'behold')} />
          <span>
            <strong>Stopp containeren når jeg bytter Prosjekt.</strong>
            Den er startet herfra, og startes igjen når Prosjektet åpnes. Da står bare det Prosjektet som er åpent, og går.
          </span>
        </label>
      {/if}
      <h3>Det containeren har skrevet</h3>
      <pre class="logg" data-test="containerlogg">{c.logg.trim() || 'Ingenting ennå.'}</pre>
      {#if c.byggelogg.trim()}
        <h3>Siste bygging</h3>
        <pre class="logg">{c.byggelogg}</pre>
      {/if}
    {:else if fane === 'endringer' && e}
      <h3>Arbeidskopien</h3>
      <pre class="logg" data-test="status">{e.status.trim() || 'Ingen endringer.'}</pre>
      <h3>Siste commits</h3>
      <pre class="logg" data-test="commits">{e.logg.trim() || 'Ingen commits.'}</pre>
      <h3>Ikke committet</h3>
      <pre class="logg" data-test="diff">{#if e.diff.trim()}{#each e.diff.split('\n') as linje}<span class={klasse(linje)}>{linje}{'\n'}</span>{/each}{:else}Ingenting.{/if}</pre>
    {:else if fane === 'bevis' && b}
      <p class="dempet">
        Bildene agentene har tatt av websiden mens de prøvde den. De nyeste står først, og de 60 nyeste beholdes.
      </p>
      {#if b.length === 0}
        <p data-test="ingen-bevis">Ingen bilder ennå.</p>
      {/if}
      <div class="bevis" data-test="bevis">
        {#each b as bilde (bilde.fil)}
          <figure>
            <a href={`/api/bevis/${bilde.fil}`} target="_blank" rel="noopener" title="Åpner bildet i full størrelse i en egen fane">
              <img src={`/api/bevis/${bilde.fil}`} alt={bilde.navn} loading="lazy" />
            </a>
            <figcaption><strong>{bilde.navn}</strong> <span class="dempet">{bilde.tid} · {bilde.fil}</span></figcaption>
          </figure>
        {/each}
      </div>
    {:else if fane === 'opplastet' && o}
      <p class="dempet">
        Filene du har lastet opp til samtalene i dette Prosjektet. De ligger hos Ravnkodr, ikke i Prosjektets repo. Skal en fil inn i repoet, ber du en agent om å legge den der.
      </p>
      {#if o.length === 0}
        <p data-test="ingen-opplastet">Ingen filer ennå. Knappen «Last opp fil» står i linjen over samtalen.</p>
      {/if}
      <div class="filer" data-test="opplastet">
        {#each o as f (f.id)}
          <div class="fil" data-test="opplastet-fil">
            <div class="om">
              <strong>{f.navn}</strong>
              <span class="dempet">{omFil(f)}</span>
              {#if f.merknad}<span class="merknad">{f.merknad}</span>{/if}
              <code class="sti" title="Fila agenten leser">{f.sti}</code>
            </div>
            <button class="knapp" onclick={() => settInn(f)} title="Setter henvisningen til fila inn i skrivefeltet. Den sendes ikke.">Sett inn</button>
            <a class="knapp" href={adresse(f, f.fil)} target="_blank" rel="noopener" title="Fila slik du lastet den opp">Original</a>
            {#if f.tekst}
              <a class="knapp" href={adresse(f, f.tekst)} target="_blank" rel="noopener" title="Teksten agentene leser, laget av Ravnkodr">Tekstutgave</a>
            {/if}
            <button class="knapp fare" onclick={() => slett(f)}>Slett</button>
          </div>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .topp {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .topp h2 {
    margin: 0 12px 0 0;
  }
  .luft {
    flex: 1;
  }
  .bevis {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
    gap: 14px;
  }
  .bevis figure {
    margin: 0;
  }
  .bevis img {
    display: block;
    width: 100%;
    border: 1px solid var(--k15-linje);
    border-radius: 6px;
  }
  .bevis figcaption {
    margin-top: 4px;
    overflow-wrap: anywhere;
  }
  .fil {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 10px 0;
    border-top: 1px solid var(--k15-linje);
  }
  .fil .om {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .fil a.knapp {
    text-decoration: none;
  }
  .merknad {
    color: var(--k15-blaagraa-mork);
    font-size: 12px;
  }
  .sti {
    font-size: 11px;
    color: var(--k15-noytralgraa);
    overflow-wrap: anywhere;
  }
  .handlinger {
    display: flex;
    gap: 8px;
  }
  .regel {
    margin: 14px 0 0;
    padding: 10px 12px;
    background: var(--k15-flate);
    border: 1px solid var(--k15-linje);
    border-radius: 8px;
    color: var(--k15-blaagraa-mork);
  }
</style>
