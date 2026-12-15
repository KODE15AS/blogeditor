<script lang="ts">
  // «Er du sikker?» med OK og Avbryt. Ligger over dialogen den hører
  // til. Avbryt har fokus, så Enter ikke sletter ved et uhell.
  import { onMount, type Snippet } from 'svelte'

  let {
    tittel = 'Er du sikker?',
    ok = 'OK',
    arbeider = false,
    arbeiderTekst = 'Sletter …',
    bekreft,
    avbryt,
    children,
  }: {
    tittel?: string
    ok?: string
    arbeider?: boolean
    arbeiderTekst?: string
    bekreft: () => void
    avbryt: () => void
    children: Snippet
  } = $props()

  let avbrytKnapp = $state<HTMLButtonElement | null>(null)
  onMount(() => avbrytKnapp?.focus())
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && !arbeider && (e.preventDefault(), avbryt())} />

<div class="slor over" role="presentation" onclick={(e) => e.target === e.currentTarget && !arbeider && avbryt()}>
  <div class="dialog sporsmaal" role="alertdialog" aria-modal="true" aria-labelledby="bekreft-tittel" data-test="bekreft-dialog">
    <h2 id="bekreft-tittel">{tittel}</h2>
    {@render children()}
    <div class="knapper">
      <button class="knapp" bind:this={avbrytKnapp} onclick={avbryt} disabled={arbeider} data-test="bekreft-avbryt">Avbryt</button>
      <button class="knapp fare fylt" onclick={bekreft} disabled={arbeider} data-test="bekreft-ok">{arbeider ? arbeiderTekst : ok}</button>
    </div>
  </div>
</div>

<style>
  .slor.over {
    z-index: 25;
    align-items: center;
  }
  .sporsmaal {
    width: min(460px, 100%);
  }
  .sporsmaal :global(p) {
    margin: 0 0 8px;
  }
  .sporsmaal :global(.advarsel) {
    color: var(--k15-signal-rod);
  }
  .knapp.fylt {
    background: var(--k15-signal-rod);
    color: var(--k15-hvit);
    min-width: 84px;
  }
  .knapp.fylt:hover:not(:disabled) {
    background: var(--k15-signal-rod);
    filter: brightness(0.93);
  }
</style>
