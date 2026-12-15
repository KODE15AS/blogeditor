<script lang="ts">
  // Ruten til høyre for samtalen: websiden til Prosjektet som er åpent.
  // Er containeren startet herfra, vises den under /web/ og lastes på
  // nytt når containeren er startet på nytt. Er Prosjektet i drift,
  // vises adressene fra README. Ellers står det her hva som mangler.
  import { kall, type Lenke, type Tilstand } from './api'

  let { t, velg }: { t: Tilstand | null; velg: () => void } = $props()

  let ramme = $state<HTMLIFrameElement | null>(null)
  let sti = $state('/')
  let feil = $state('')
  let starter = $state(false)
  // Starten til containeren som rammen sist viste.
  let vist = ''

  function lastPaaNytt() {
    if (!ramme || !t?.web) return
    forsok = 0
    try {
      // Siden brukeren står på, ikke startsiden.
      ramme.contentWindow!.location.reload()
    } catch {
      ramme.src = t.web.adresse
    }
  }

  $effect(() => {
    const start = t?.web?.start ?? ''
    if (!start) return
    if (vist && vist !== start) lastPaaNytt()
    vist = start
  })

  // Faller nettet ut mens siden lastes, viser nettleseren sin egen
  // feilside, og den laster seg ikke på nytt. Den kan ikke leses herfra,
  // og det er slik den kjennes igjen. Da prøves det igjen noen ganger.
  const FORSOK = 6
  let forsok = $state(0)

  function lastet() {
    try {
      const adresse = ramme!.contentWindow!.location
      sti = (adresse.pathname.replace(/^\/web/, '') || '/') + adresse.search
      forsok = 0
    } catch {
      if (forsok >= FORSOK) return
      forsok += 1
      setTimeout(() => {
        if (ramme && t?.web) ramme.src = t.web.adresse
      }, 1500)
    }
  }

  async function byggOgStart() {
    feil = ''
    starter = true
    try {
      await kall('POST', '/api/container', { handling: 'start' })
    } catch (e) {
      feil = (e as Error).message
    } finally {
      starter = false
    }
  }

  const tilstand = $derived(t?.container.tilstand ?? '')

  // --- Prosjekter i drift ---
  // Lenkene i README som lar seg vise i en ramme. Den første vises med
  // en gang, de andre åpnes i en egen fane.
  let iRamme = $state<Record<string, boolean>>({})
  let vistLenke = $state('')
  let visLenker = $state(false)
  const lenkenokkel = $derived(t?.aapent && !t.web ? `${t.aapent}|${t.i_drift}|${t.lenker.map((l) => l.url).join('|')}` : '')

  $effect(() => {
    const nokkel = lenkenokkel
    iRamme = {}
    vistLenke = ''
    visLenker = false
    if (!nokkel || !t?.i_drift) return
    const lenker = t.lenker
    let gjelder = true
    Promise.all(
      lenker.map(async (l) => {
        try {
          return [l.url, (await kall<{ ramme: boolean }>('GET', `/api/ramme?url=${encodeURIComponent(l.url)}`)).ramme] as const
        } catch {
          return [l.url, false] as const
        }
      }),
    ).then((svar) => {
      if (!gjelder) return
      iRamme = Object.fromEntries(svar)
      // Repoet hos GitHub er ikke websiden til Prosjektet. Adressen
      // med navnet til Prosjektet er den, når den finnes.
      const mulige = lenker.filter((l) => iRamme[l.url] && !l.url.includes('github.com'))
      const navn = (t?.repo ?? '').toLowerCase()
      vistLenke = (mulige.find((l) => l.url.toLowerCase().startsWith(`https://${navn}.`)) ?? mulige[0])?.url ?? ''
    })
    return () => {
      gjelder = false
    }
  })

  const lenken = $derived<Lenke | undefined>(t?.lenker.find((l) => l.url === vistLenke))
</script>

{#snippet lenkeliste()}
  {#if t && t.lenker.length}
    <ul class="lenker" data-test="lenker">
      {#each t.lenker as l}
        <li>
          <div class="hva">
            <strong>{l.hva}</strong>
            <span class="dempet">{l.tilgang}</span>
            <span class="adresse">{l.url}</span>
          </div>
          {#if iRamme[l.url]}
            <button class="knapp" onclick={() => ((vistLenke = l.url), (visLenker = false))}>Vis her</button>
          {/if}
          <a class="knapp" href={l.url} target="_blank" rel="noopener">Egen fane</a>
        </li>
      {/each}
    </ul>
  {/if}
{/snippet}

{#if t?.aapent && t.web}
  <div class="linje">
    <span class="kicker">Webside</span>
    <span class="sti" title="Stien i Prosjektets web-UI">{sti}</span>
    {#if forsok >= FORSOK}
      <span class="merke feilet">websiden lot seg ikke laste</span>
    {:else if tilstand === 'bygger'}
      <span class="merke">bygger ny …</span>
    {:else if tilstand === 'feilet'}
      <span class="merke feilet" title={t.container.melding}>byggingen feilet, forrige utgave vises</span>
    {/if}
    <span class="luft"></span>
    <button class="knapp" onclick={lastPaaNytt} title="Last websiden på nytt" data-test="web-last">Last på nytt</button>
    <a class="knapp" href={t.web.egen} target="_blank" rel="noopener" title="Åpne websiden i en egen fane, på sin egen adresse. Ctrl+F5 der henter siste bygging." data-test="web-egen">Egen fane</a>
  </div>
  {#key t.aapent}
    <iframe bind:this={ramme} src={t.web.adresse} title="Websiden til Prosjektet" onload={lastet} data-test="web"></iframe>
  {/key}
{:else if t?.aapent && t.i_drift && lenken && !visLenker}
  <div class="linje">
    <span class="kicker">I drift</span>
    <span class="sti" title={lenken.url}>{lenken.hva} · {lenken.url}</span>
    <span class="luft"></span>
    <button class="knapp" onclick={() => (visLenker = true)} title="Adressene til Prosjektet, fra README" data-test="web-lenker">Lenker</button>
    <a class="knapp" href={lenken.url} target="_blank" rel="noopener" title="Åpne siden i en egen fane">Egen fane</a>
  </div>
  {#key lenken.url}
    <iframe src={lenken.url} title={lenken.hva} data-test="web-drift"></iframe>
  {/key}
{:else}
  <div class="tom">
    <div class="kort" class:bredt={!!t?.lenker.length && (t.i_drift || tilstand === 'kjorer')}>
      {#if !t?.aapent}
        <span class="kicker">Ravnkodr</span>
        <h1>Velg et Prosjekt</h1>
        <p>Samtalen med agentene står til venstre. Her vises websiden til Prosjektet, slik samtalen bygger den.</p>
        <button class="knapp primar" onclick={velg} data-test="web-velg">Velg Prosjekt</button>
      {:else if tilstand === 'bygger'}
        <span class="kicker">{t.aapent}</span>
        <h1>Bygger containeren …</h1>
        <p>Websiden vises her når containeren er oppe.</p>
      {:else if tilstand === 'feilet'}
        <span class="kicker">{t.aapent}</span>
        <h1>Containeren startet ikke</h1>
        <p>{t.container.melding || 'Se byggeloggen under knappen for containeren i stripen.'}</p>
        <button class="knapp primar" onclick={byggOgStart} disabled={starter}>Bygg og start</button>
      {:else if t.i_drift}
        <span class="kicker">{t.aapent}</span>
        <h1>Prosjektet er i drift</h1>
        <p>
          Containeren kjørte da du åpnet Prosjektet. Ravnkodr lar den stå, også når du bytter Prosjekt. Agentene setter en endring i drift ved å bygge containeren
          på nytt.
        </p>
        {#if t.lenker.length}
          {@render lenkeliste()}
        {:else}
          <p>README har ingen tabell under «Lenker», så Ravnkodr vet ikke hvor tjenesten svarer.</p>
        {/if}
      {:else if tilstand === 'kjorer'}
        <span class="kicker">{t.aapent}</span>
        <h1>Ingen webside å vise</h1>
        <p>Containeren kjører, men oppgir ingen port. Websiden vises her når <code>Dockerfile</code> har <code>EXPOSE</code> med porten tjenesten svarer på.</p>
        {@render lenkeliste()}
      {:else if t.selv}
        <span class="kicker">{t.aapent}</span>
        <h1>Dette er Ravnkodr selv</h1>
        <p>Ravnkodr kan ikke bygge eller stoppe containeren den kjører i. Det gjøres fra raven, med <code>docker compose up -d --build</code> i <code>~/dev/ravnkodr</code>.</p>
      {:else if !t.container.compose}
        <span class="kicker">{t.aapent}</span>
        <h1>Ingen container</h1>
        <p>Prosjektet har ingen Compose-fil i roten av repoet. Websiden vises her når Prosjektet har en <code>compose.yaml</code> med en tjeneste som svarer på en port.</p>
      {:else}
        <span class="kicker">{t.aapent}</span>
        <h1>{tilstand === 'stoppet' ? 'Containeren er stoppet' : 'Containeren er ikke startet'}</h1>
        <p>Ravnkodr starter ingenting når du åpner et Prosjekt. Bygg og start containeren her, eller la agentene gjøre det. Da vises websiden i denne ruten.</p>
        <button class="knapp primar" onclick={byggOgStart} disabled={starter} data-test="web-start">Bygg og start</button>
      {/if}
      {#if feil}<p class="feil">{feil}</p>{/if}
    </div>
  </div>
{/if}

<style>
  .linje {
    height: 36px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 12px;
    background: var(--k15-hvit);
    border-bottom: 1px solid var(--k15-linje);
  }
  .kicker {
    font-family: var(--k15-font-heading);
    font-size: 11px;
    letter-spacing: 2px;
    text-transform: uppercase;
    color: var(--k15-noytralgraa);
  }
  .sti {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 12px;
    color: var(--k15-blaagraa-mork);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .merke {
    font-size: 12px;
    color: var(--k15-signal-gul);
    white-space: nowrap;
  }
  .merke.feilet {
    color: var(--k15-signal-rod);
  }
  .luft {
    flex: 1;
  }
  .linje .knapp {
    padding: 3px 12px;
    text-decoration: none;
  }
  iframe {
    width: 100%;
    height: calc(100% - 36px);
    border: none;
    display: block;
    background: var(--k15-hvit);
  }
  .tom {
    height: 100%;
    overflow: auto;
    padding: 10vh 24px 24px;
  }
  .kort.bredt {
    max-width: 760px;
  }
  .lenker {
    list-style: none;
    padding: 0;
    margin: 0;
  }
  .lenker li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 0;
    border-top: 1px solid var(--k15-linje);
  }
  .lenker .knapp {
    text-decoration: none;
  }
  .hva {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .adresse {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 12px;
    color: var(--k15-blaagraa-lys);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .kort {
    max-width: 560px;
    margin: 0 auto;
    background: var(--k15-hvit);
    border: 1px solid var(--k15-linje);
    border-radius: 14px;
    padding: 24px 28px;
  }
  h1 {
    font-family: var(--k15-font-heading);
    font-weight: 400;
    font-size: 26px;
    line-height: 1.2;
    color: var(--k15-blaagraa-mork);
    margin: 8px 0 12px;
  }
  p {
    color: var(--k15-noytralgraa);
    font-size: 15px;
    line-height: 1.6;
    margin: 0 0 18px;
  }
  p:last-child {
    margin-bottom: 0;
  }
  code {
    background: var(--k15-flate);
    padding: 1px 6px;
    border-radius: 4px;
    color: var(--k15-blaagraa-mork);
  }
</style>
