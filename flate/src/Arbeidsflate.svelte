<script lang="ts">
  // Høyre rute: innlegget. Topplinjen har det som brukes hele tiden.
  // Editoren kommer i etappe 2.
  let {
    visSamtale,
    byttSamtale,
    innstillinger,
    meld,
  }: {
    visSamtale: boolean
    byttSamtale: () => void
    innstillinger: () => void
    meld: (melding: string, erFeil?: boolean) => void
  } = $props()
</script>

<header class="topp">
  <button class="ikon" onclick={byttSamtale} title={visSamtale ? 'Skjul samtalen' : 'Vis samtalen'} aria-label="Vis eller skjul samtalen" data-test="bytt-samtale">
    <svg viewBox="0 0 20 20" aria-hidden="true">
      <rect x="2.5" y="3.5" width="15" height="13" rx="1.5" />
      <path d="M7.5 3.5v13" />
    </svg>
  </button>
  <img class="logo" src="/flate/kode15-app-logo.png" alt="KODE15.app" />
  <span class="navn">Blogeditor</span>
  <span class="luft"></span>
  <button class="knapp" onclick={innstillinger} title="Agentene og modellene" data-test="innstillinger">Innstillinger</button>
</header>
<div class="tomt">
  <p>Editoren kommer her.</p>
  <button class="knapp" onclick={() => meld('Blogeditor svarer.')}>Prøv</button>
</div>

<style>
  .topp {
    height: var(--stripe);
    background: var(--k15-hvit);
    border-bottom: 1px solid var(--k15-linje);
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 14px 0 8px;
  }
  .logo {
    height: 26px;
    width: auto;
    display: block;
  }
  .navn {
    font-family: var(--k15-font-heading);
    color: var(--k15-blaagraa-mork);
    font-size: 15px;
  }
  .luft {
    flex: 1;
  }
  .tomt {
    padding: 48px;
    color: var(--k15-noytralgraa);
  }
</style>
