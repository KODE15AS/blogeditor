<script lang="ts">
  // Innstillingene for agentene. Fanen «Valg» er det Jørn bestemmer:
  // hvem han snakker med, rekkefølgen i et oppdrag, modellen for hvert
  // trinn og bremsene. Fanen «Modeller» er lista hans: Opper har over
  // tusen modeller, og modellen for et trinn velges blant dem han har
  // lagt i lista. Fanen «Agenter» viser det som gjelder for hver agent:
  // modusen i Zoo Code den svarer til, modellen fra Opper, verktøyene
  // og rollen. Den kan bare leses.
  import { onMount } from 'svelte'
  import { kall, type Agent, type Innstillinger, type InnstillingerSvar, type Modell } from './api'

  let { lukk, lagret }: { lukk: () => void; lagret: () => void } = $props()

  let i = $state<Innstillinger | null>(null)
  let trinn = $state<string[]>([])
  let agenter = $state<Agent[]>([])
  let modeller = $state<Modell[]>([])
  let feil = $state('')
  let lagrer = $state(false)
  let fane = $state<'valg' | 'modeller' | 'agenter'>('valg')
  // Søket i katalogen hos Opper.
  let sok = $state('')
  let produsent = $state('')
  let utvalg = $state<'egne' | 'samlinger' | 'alle'>('egne')
  const TAK = 120

  const trinnnavn: Record<string, string> = { sterk: 'Sterk', middels: 'Middels', rask: 'Rask', kontroll: 'Kontroll' }
  const nivaanavn: Record<string, string> = { '': 'Modellens eget', none: 'Ingen', minimal: 'Minimalt', low: 'Lavt', medium: 'Middels', high: 'Høyt', xhigh: 'Svært høyt', max: 'Høyest' }

  onMount(async () => {
    try {
      const [svar, liste] = await Promise.all([kall<InnstillingerSvar>('GET', '/api/innstillinger'), kall<Modell[]>('GET', '/api/modeller')])
      i = svar.innstillinger
      trinn = svar.trinn
      agenter = svar.agenter
      modeller = liste
    } catch (e) {
      feil = (e as Error).message
    }
  })

  const fartnavn: Record<string, string> = { very_fast: 'svært rask', fast: 'rask', medium: 'middels rask', slow: 'langsom' }
  const kvalitetnavn: Record<string, string> = { good: 'god', high: 'høy', great: 'svært god', best: 'best' }

  const oppslag = $derived(new Map(modeller.map((m) => [m.id, m])))
  const modell = (id: string) => oppslag.get(id)

  /** Trinnene som bruker modellen. */
  const brukes = (id: string) => (i ? trinn.filter((t) => i!.trinn[t].modell === id) : [])

  const tusen = (n: number) => (n >= 1_000_000 ? `${+(n / 1_000_000).toFixed(1)}M` : `${Math.round(n / 1000)}k`)
  const ganger = (n: number) => String(n).replace('.', ',')
  function fakta(m: Modell): string {
    const pris = `${tusen(m.kontekst)} kontekst. $${m.pris_inn} inn og $${m.pris_ut} ut per million tokens.`
    if (!m.tillegg) return pris
    const hvor_mye = m.tillegg.inn === m.tillegg.ut ? `${ganger(m.tillegg.inn)} ganger så mye` : `${ganger(m.tillegg.inn)} ganger så mye inn og ${ganger(m.tillegg.ut)} ganger så mye ut`
    return `${pris} Et kall med over ${tusen(m.tillegg.over)} tokens inn koster ${hvor_mye}.`
  }
  /** Hvem som kjører modellen, slik det står i lista. */
  function hvor(m: Modell): string {
    if (m.samling) return `${m.produsent}, Opper velger leverandør`
    const utgave = m.utgave ? `, utgaven «${m.utgave}»` : ''
    return m.egen || m.leverandor === m.produsent ? `${m.produsent}${utgave}` : `${m.produsent}, kjøres av ${m.leverandor}${utgave}`
  }

  // Skilletegn teller ikke i søket: «gpt5.5» finner «GPT-5.5».
  const flat = (s: string) => s.toLowerCase().replace(/[-._:/\s]+/g, '')
  const sokbar = $derived(new Map(modeller.map((m) => [m.id, flat(`${m.navn} ${m.id} ${m.produsent} ${m.leverandor}`)])))
  const ord = $derived(sok.trim().toLowerCase().split(/\s+/).filter(Boolean).map(flat).filter(Boolean))

  const produsenter = $derived(
    [...new Set(modeller.map((m) => m.produsent).filter(Boolean))].sort((a, b) => a.localeCompare(b, 'nb')),
  )
  /** Treffene på søket og produsenten, uansett leverandør. */
  const sokt = $derived(
    modeller.filter((m) => (!produsent || m.produsent === produsent) && ord.every((o) => sokbar.get(m.id)!.includes(o))),
  )
  const treff = $derived(sokt.filter((m) => utvalg === 'alle' || (utvalg === 'egne' ? m.egen : m.samling)))
  // Nyeste først innen hver produsent.
  const grupper = $derived.by(() => {
    const ut = new Map<string, Modell[]>()
    const sortert = [...treff].sort(
      (a, b) => a.produsent.localeCompare(b.produsent, 'nb') || b.utgitt.localeCompare(a.utgitt) || a.navn.localeCompare(b.navn, 'nb', { numeric: true }) || a.id.localeCompare(b.id),
    )
    for (const m of sortert.slice(0, TAK)) ut.set(m.produsent || 'Ukjent produsent', [...(ut.get(m.produsent || 'Ukjent produsent') ?? []), m])
    return [...ut]
  })

  function leggTil(id: string) {
    if (i && !i.modeller.includes(id)) i.modeller.push(id)
  }

  function fjern(id: string) {
    if (i && brukes(id).length === 0) i.modeller = i.modeller.filter((x) => x !== id)
  }

  function byttModell(t: string) {
    if (!i) return
    // Tenkenivået beholdes bare når den nye modellen har det.
    const m = modell(i.trinn[t].modell)
    if (m && i.trinn[t].tenkenivaa && !m.tenkenivaaer.includes(i.trinn[t].tenkenivaa)) i.trinn[t].tenkenivaa = ''
  }

  async function lagre() {
    if (!i) return
    feil = ''
    lagrer = true
    try {
      await kall('PUT', '/api/innstillinger', $state.snapshot(i))
      lagret()
    } catch (e) {
      feil = (e as Error).message
    } finally {
      lagrer = false
    }
  }
</script>

<div class="slor" role="presentation">
  <form class="dialog" onsubmit={(e) => (e.preventDefault(), lagre())} data-test="innstillinger-dialog">
    <h2>Innstillinger</h2>
    <div class="faner" role="tablist">
      <button type="button" role="tab" aria-selected={fane === 'valg'} class:valgt={fane === 'valg'} onclick={() => (fane = 'valg')} data-test="fane-valg">Valg</button>
      <button type="button" role="tab" aria-selected={fane === 'modeller'} class:valgt={fane === 'modeller'} onclick={() => (fane = 'modeller')} data-test="fane-modeller">Modeller</button>
      <button type="button" role="tab" aria-selected={fane === 'agenter'} class:valgt={fane === 'agenter'} onclick={() => (fane = 'agenter')} data-test="fane-agenter">Agenter</button>
    </div>
    {#if !i}
      <p class="dempet">{feil || 'Henter …'}</p>
    {:else if fane === 'agenter'}
      <p class="dempet">
        Det som gjelder for hver agent nå. Agentene er modusene i Zoo Code, og Dirigent er den som deler ut arbeidet (Orchestrator). Modellen og tenkenivået følger trinnet og velges
        under «Valg». Verktøyene og rollene står i hugr/agenter.json i Ravnkodr.
      </p>
      {#each agenter as a}
        {@const valg = i.trinn[a.trinn]}
        {@const m = modell(valg.modell)}
        <section class="agent" data-test={`agent-${a.modus}`}>
          <div class="navn">
            <strong>{a.navn}</strong>
            {#if a.tilsvarer}<span class="dempet">{a.tilsvarer} i Zoo Code</span>{:else}<span class="dempet">egen i Ravnkodr</span>{/if}
            <span class="luft"></span>
            <span class="merke">{trinnnavn[a.trinn] ?? a.trinn}</span>
          </div>
          <div>{a.gjor}</div>
          <dl>
            <dt>Modell</dt>
            <dd>
              {#if m}{m.navn} <span class="dempet">({m.id})</span>{:else}{valg.modell}{/if}
            </dd>
            <dt>Tenkenivå</dt>
            <dd>{nivaanavn[valg.tenkenivaa] ?? valg.tenkenivaa}</dd>
            {#if m}
              <dt>Fra Opper</dt>
              <dd>
                {hvor(m)}. {fakta(m)}
                {#if m.tenkenivaaer.length}Tenkenivåer: {m.tenkenivaaer.map((n) => (nivaanavn[n] ?? n).toLowerCase()).join(', ')}.{/if}
              </dd>
            {:else if modeller.length > 0}
              <dt>Fra Opper</dt>
              <dd class="feil">Opper har ingen modell som heter dette.</dd>
            {/if}
            <dt>Kan</dt>
            <dd>{a.verktoy.join(', ')}</dd>
          </dl>
          <details>
            <summary>Rollen</summary>
            <p>{a.rolle}</p>
          </details>
        </section>
      {/each}
    {:else if fane === 'modeller'}
      <p class="dempet">
        Lista di er modellene du velger mellom for hvert trinn under «Valg». Opper har {modeller.length} modeller som agentene kan bruke. Legg til dem du vil ha for hånden, og fjern dem
        du ikke bruker. Lista lagres med «Lagre».
      </p>
      <h3>Lista di</h3>
      <div data-test="min-liste">
        {#each i.modeller as id (id)}
          {@const m = modell(id)}
          {@const hos = brukes(id)}
          <div class="modell" data-test={`mine-${id}`}>
            <div>
              <strong>{m?.navn ?? id}</strong>
              {#each hos as t}<span class="merke">{trinnnavn[t] ?? t}</span>{/each}
              <div class="dempet">{id}</div>
              {#if m}
                <div class="dempet">{hvor(m)}. {fakta(m)}</div>
                {#if m.sperret}<div class="dempet feil">Kan ikke velges: {m.sperret}.</div>{/if}
                {#if m.tas_ut}<div class="dempet feil">Opper tar den ut {m.tas_ut}.</div>{/if}
              {:else if modeller.length > 0}
                <div class="dempet feil">Opper har ingen modell som heter dette.</div>
              {/if}
            </div>
            <button
              type="button"
              class="knapp"
              disabled={hos.length > 0}
              title={hos.length > 0 ? `Brukes av trinnet ${hos.map((t) => trinnnavn[t] ?? t).join(' og ')}. Velg en annen modell for trinnet under «Valg» først.` : 'Fjern fra lista'}
              onclick={() => fjern(id)}
              data-test={`fjern-${id}`}>Fjern</button
            >
          </div>
        {/each}
      </div>

      <h3>Legg til fra Opper</h3>
      {#if modeller.length === 0}
        <p class="dempet feil">Fikk ikke modellista fra Opper. Prøv igjen om litt.</p>
      {:else}
        <div class="filter">
          <input class="felt" type="search" bind:value={sok} placeholder="Søk på navn, for eksempel gemini flash" data-test="modellsok" />
          <select class="felt" bind:value={produsent} title="Produsent" data-test="produsent">
            <option value="">Alle produsenter</option>
            {#each produsenter as p}
              <option value={p}>{p}</option>
            {/each}
          </select>
          <select class="felt" bind:value={utvalg} title="Hvem som kjører modellen" data-test="utvalg">
            <option value="egne">Hos produsenten selv</option>
            <option value="samlinger">Opper velger leverandør</option>
            <option value="alle">Alle leverandører</option>
          </select>
        </div>
        <p class="dempet" data-test="treff">
          {#if treff.length > TAK}Viser {TAK} av {treff.length} modeller. Søk for å snevre inn.{:else}{treff.length} {treff.length === 1 ? 'modell' : 'modeller'}.{/if}
          {#if utvalg !== 'alle' && sokt.length > treff.length}
            <button type="button" class="lenke" onclick={() => (utvalg = 'alle')} data-test="vis-alle">Vis alle {sokt.length} med andre leverandører</button>
          {/if}
        </p>
        <div class="katalog" data-test="katalog">
          {#each grupper as [navn, liste] (navn)}
            <div class="gruppe">{navn}</div>
            {#each liste as m (m.id)}
              {@const inne = i.modeller.includes(m.id)}
              <div class="modell" data-test={`opper-${m.id}`}>
                <div>
                  <strong>{m.navn}</strong>
                  <div class="dempet">{m.id}</div>
                  <div class="dempet">
                    {#if !m.egen}{hvor(m)}.{/if}
                    {fakta(m)}
                    {#if m.fart || m.kvalitet}Opper sier: {[fartnavn[m.fart], kvalitetnavn[m.kvalitet] && `${kvalitetnavn[m.kvalitet]} kvalitet`].filter(Boolean).join(', ')}.{/if}
                    {#if m.utgitt}Kom {m.utgitt}.{/if}
                  </div>
                  {#if m.sperret}<div class="dempet feil">Kan ikke velges: {m.sperret}.</div>{/if}
                  {#if m.tas_ut}<div class="dempet feil">Opper tar den ut {m.tas_ut}.</div>{/if}
                </div>
                {#if inne}
                  <span class="dempet">I lista</span>
                {:else}
                  <button type="button" class="knapp" disabled={!!m.sperret} title={m.sperret ?? 'Legg i lista di'} onclick={() => leggTil(m.id)} data-test={`legg-til-${m.id}`}>Legg til</button>
                {/if}
              </div>
            {/each}
          {:else}
            <p class="dempet">{sokt.length > 0 ? 'Ingen av treffene er i dette utvalget. Velg «Alle leverandører» for å se dem.' : 'Ingen modeller passer med søket.'}</p>
          {/each}
        </div>
      {/if}
    {:else}
      <h3>Hvem snakker du med?</h3>
      <label class="rad">
        <input type="radio" bind:group={i.samtale} value="dirigent" data-test="samtale-dirigent" />
        <span><strong>Bare Dirigent.</strong> Dirigent deler oppdraget ut til de andre agentene.</span>
      </label>
      <label class="rad">
        <input type="radio" bind:group={i.samtale} value="velg" data-test="samtale-velg" />
        <span><strong>Jeg velger agent selv.</strong> Agenten velges i linjen over samtalen, og neste samtale starter hos den.</span>
      </label>

      <h3>Rekkefølgen i et oppdrag</h3>
      <label class="rad">
        <input type="radio" bind:group={i.rekkefolge} value="fast" data-test="rekkefolge-fast" />
        <span><strong>Alltid plan, kode, sjekk og kontroll.</strong> Hvert oppdrag som endrer kode, starter med en plan fra Arkitekt og slutter med at Kontrollør prøver resultatet.</span>
      </label>
      <label class="rad">
        <input type="radio" bind:group={i.rekkefolge} value="dirigent" data-test="rekkefolge-dirigent" />
        <span><strong>Dirigent avgjør.</strong> Små endringer går rett til Koder, uten plan og kontroll. Sjekken kjøres uansett.</span>
      </label>

      <h3>Modeller</h3>
      <p class="dempet">
        Hver agent bruker modellen til trinnet sitt. Du velger blant modellene i lista di. Trinnet Kontroll bør ha en modell fra en annen produsent enn den som skriver koden: den ser
        andre feil.
        <button type="button" class="lenke" onclick={() => (fane = 'modeller')} data-test="endre-lista">Endre lista</button>
      </p>
      {#each trinn as t}
        {@const m = modell(i.trinn[t].modell)}
        <div class="trinn">
          <div class="hvem">
            <strong>{trinnnavn[t] ?? t}</strong>
            <div class="dempet">
              {agenter
                .filter((a) => a.trinn === t)
                .map((a) => a.navn)
                .join(', ')}
            </div>
          </div>
          <div>
            <select class="felt" bind:value={i.trinn[t].modell} onchange={() => byttModell(t)} data-test={`modell-${t}`}>
              {#each i.modeller as id (id)}
                {@const valg = modell(id)}
                <option value={id} disabled={!!valg?.sperret && id !== i.trinn[t].modell}>{valg ? `${valg.navn} (${id})` : id}</option>
              {/each}
            </select>
            <div class="dempet" class:feil={(modeller.length > 0 && !m) || !!m?.sperret}>
              {#if m?.sperret}
                Kan ikke velges: {m.sperret}.
              {:else if m}
                {fakta(m)}
              {:else if modeller.length > 0}
                Opper har ingen modell som heter dette.
              {/if}
            </div>
          </div>
          <select class="felt" bind:value={i.trinn[t].tenkenivaa} title="Tenkenivå" data-test={`tenkenivaa-${t}`}>
            <option value="">{nivaanavn['']}</option>
            {#each m?.tenkenivaaer ?? [] as n}
              <option value={n}>{nivaanavn[n] ?? n}</option>
            {/each}
          </select>
        </div>
      {/each}

      <h3>Bremser</h3>
      <label class="rad">
        <input type="checkbox" bind:checked={i.vakt} data-test="vakt" />
        <span><strong>Sikkerhetsvakten.</strong> Stopper kommandoer som ødelegger, og sier grunnen til agenten.</span>
      </label>
      <div class="tak">
        <label>
          <span>Tak på antall kall per oppdrag</span>
          <input class="felt" type="number" min="1" bind:value={i.tak_kall} placeholder="Ikke noe tak" data-test="tak-kall" />
        </label>
        <label>
          <span>Tak på kostnad per oppdrag, i dollar</span>
          <input class="felt" type="number" min="0.1" step="0.1" bind:value={i.tak_kostnad} placeholder="Ikke noe tak" data-test="tak-kostnad" />
        </label>
      </div>
      <p class="dempet">Når et tak nås, stopper Zoo Code og spør deg.</p>
    {/if}
    {#if i && feil}<p class="feil" data-test="innstillinger-feil">{feil}</p>{/if}
    <div class="knapper">
      {#if fane === 'agenter'}
        <button type="button" class="knapp" onclick={lukk}>Lukk</button>
      {:else}
        <button type="button" class="knapp" onclick={lukk}>Avbryt</button>
        <button type="submit" class="knapp primar" disabled={!i || lagrer} data-test="lagre">Lagre</button>
      {/if}
    </div>
  </form>
</div>

<style>
  .faner {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid var(--k15-linje);
    margin-bottom: 14px;
  }
  .faner button {
    font-family: var(--k15-font-heading);
    font-size: 11px;
    letter-spacing: 0.4px;
    text-transform: uppercase;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    padding: 6px 12px;
    margin-bottom: -1px;
    color: var(--k15-noytralgraa);
    cursor: pointer;
  }
  .faner button.valgt {
    color: var(--k15-blaagraa-mork);
    border-bottom-color: var(--k15-blaagraa-mork);
  }
  .agent {
    border-top: 1px solid var(--k15-linje);
    padding: 12px 0;
  }
  .agent .navn {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .luft {
    flex: 1;
  }
  .merke {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 1px;
    border: 1px solid var(--k15-linje);
    color: var(--k15-blaagraa-mork);
    border-radius: 999px;
    padding: 0 8px;
    line-height: 1.6;
  }
  dl {
    display: grid;
    grid-template-columns: 90px 1fr;
    gap: 2px 10px;
    margin: 8px 0 4px;
    font-size: 13px;
  }
  dt {
    color: var(--k15-noytralgraa);
  }
  dd {
    margin: 0;
  }
  details {
    font-size: 13px;
  }
  summary {
    cursor: pointer;
    color: var(--k15-blaagraa-mork);
  }
  details p {
    margin: 4px 0 0;
  }
  .modell {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 10px;
    align-items: center;
    padding: 8px 0;
    border-top: 1px solid var(--k15-linje);
  }
  .modell .merke {
    margin-left: 6px;
  }
  .filter {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .filter input {
    grid-column: 1 / -1;
  }
  .katalog {
    max-height: 44vh;
    overflow: auto;
    border: 1px solid var(--k15-linje);
    border-radius: 8px;
    padding: 0 12px;
  }
  .katalog .gruppe {
    position: sticky;
    top: 0;
    background: var(--k15-hvit);
    font-family: var(--k15-font-heading);
    font-size: 11px;
    letter-spacing: 0.4px;
    text-transform: uppercase;
    color: var(--k15-blaagraa-mork);
    padding: 8px 0 4px;
  }
  .katalog .gruppe + .modell {
    border-top: none;
  }
  .lenke {
    background: none;
    border: none;
    padding: 0;
    font-size: inherit;
    color: var(--k15-blaagraa-mork);
    text-decoration: underline;
    cursor: pointer;
  }
  .trinn {
    display: grid;
    grid-template-columns: 130px 1fr 150px;
    gap: 10px;
    align-items: start;
    padding: 8px 0;
    border-top: 1px solid var(--k15-linje);
  }
  .tak {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
    margin-top: 8px;
  }
  .tak span {
    display: block;
    font-size: 12px;
    margin-bottom: 3px;
  }
</style>
