<script lang="ts" module>
  // Ikonene i flaten: enkle streker i 20 × 20, som i linjen over samtalen.
  const STIER: Record<string, string[]> = {
    lenke: ['M8.5 11.5a3 3 0 0 0 4.2 0l2.6-2.6a3 3 0 0 0-4.2-4.2l-.8.8', 'M11.5 8.5a3 3 0 0 0-4.2 0l-2.6 2.6a3 3 0 0 0 4.2 4.2l.8-.8'],
    sitat: ['M4.5 13.5c0-3 1-5.200 3.500-7', 'M11 13.5c0-3 1-5.200 3.500-7', 'M4.500 13.500h2.800v-2.800h-2.500', 'M11 13.500h2.800v-2.800h-2.500'],
    avsnitt: ['M4 5.500h12', 'M4 10h12', 'M4 14.500h7'],
    bilde: ['M3.5 4.500h13v11h-13z', 'M3.500 13l3.500-3.500 3 3 2.500-2.500 4 4', 'M12.800 7.800h.01'],
    galleri: ['M3.500 3.500h5.500v5.500h-5.500z', 'M11 3.500h5.500v5.500h-5.500z', 'M3.500 11h5.500v5.500h-5.500z', 'M11 11h5.500v5.500h-5.500z'],
    venstre: ['M3.500 4h13', 'M3.500 7.500h7v5h-7z', 'M13 8.500h3.500', 'M13 11.500h3.500', 'M3.500 16h13'],
    midt: ['M3.500 4h13', 'M6.500 7.500h7v5h-7z', 'M3.500 16h13'],
    hoyre: ['M3.500 4h13', 'M9.500 7.500h7v5h-7z', 'M3.500 8.500h3.500', 'M3.500 11.500h3.500', 'M3.500 16h13'],
    bred: ['M6 4h8', 'M3.500 7.500h13v5h-13z', 'M6 16h8'],
    full: ['M2 6.500h16v7h-16z', 'M6 3.500h8', 'M6 16.500h8'],
    ingen: ['M5 4h10', 'M5 7.500h10v5h-10z', 'M5 16h10'],
    tekstvenstre: ['M4 5h12', 'M4 8.500h8', 'M4 12h12', 'M4 15.500h8'],
    tekstmidt: ['M4 5h12', 'M6 8.500h8', 'M4 12h12', 'M6 15.500h8'],
    teksthoyre: ['M4 5h12', 'M8 8.500h8', 'M4 12h12', 'M8 15.500h8'],
    angre: ['M7 5 3.500 8.500 7 12', 'M3.500 8.500h8a4.500 4.500 0 0 1 0 9h-2.500'],
    gjorom: ['M13 5l3.500 3.500-3.500 3.500', 'M16.500 8.500h-8a4.500 4.500 0 0 0 0 9h2.500'],
    slett: ['M4.500 6h11', 'M8 6v-2h4v2', 'M6 6l.700 10h6.600l.700-10', 'M8.500 9v4.500', 'M11.500 9v4.500'],
    opp: ['M10 15.500v-11', 'M5.500 9l4.500-4.500 4.500 4.500'],
    ned: ['M10 4.500v11', 'M5.500 11l4.500 4.500 4.500-4.500'],
    grep: ['M7.500 5.500h.01', 'M12.500 5.500h.01', 'M7.500 10h.01', 'M12.500 10h.01', 'M7.500 14.500h.01', 'M12.500 14.500h.01'],
    pluss: ['M10 4.500v11', 'M4.500 10h11'],
    lukk: ['M5.500 5.500l9 9', 'M14.500 5.500l-9 9'],
    panel: ['M2.500 3.500h15v13h-15z', 'M7.500 3.500v13'],
    meny: ['M4.500 10h.01', 'M10 10h.01', 'M15.500 10h.01'],
    bytt: ['M4 8a6 6 0 0 1 10.500-2.500l1.500 1.500', 'M16 3.500v3.500h-3.500', 'M16 12a6 6 0 0 1-10.500 2.500l-1.500-1.500', 'M4 16.500v-3.500h3.500'],
    beskjaer: ['M6 2.500v11.500h11.500', 'M2.500 6h11.500v11.500'],
    liste: ['M7 5.500h9', 'M7 10h9', 'M7 14.500h9', 'M4 5.500h.01', 'M4 10h.01', 'M4 14.500h.01'],
    stil: ['M4 16l1-4 8.500-8.500 3 3-8.500 8.500z', 'M12 5l3 3'],
    hake: ['M4.500 10.500l3.500 3.500 7.500-8'],
    ut: ['M11.500 4.500h4v4', 'M15.500 4.500l-6.500 6.500', 'M14 11.500v4h-9.500v-9.500h4'],
    tekst: ['M4.500 5v-1h11v1', 'M10 4v12', 'M8 16h4'],
  }
</script>

<script lang="ts">
  let { navn, tykk = false }: { navn: string; tykk?: boolean } = $props()
</script>

<svg viewBox="0 0 20 20" aria-hidden="true" class:tykk>
  {#each STIER[navn] ?? [] as d}<path {d} />{/each}
</svg>

<style>
  svg {
    height: 18px;
    width: 18px;
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  /* Prikkene i grepet og menyen er streker uten lengde. */
  svg.tykk {
    stroke-width: 2.4;
  }
</style>
