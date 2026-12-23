<script lang="ts">
  // Le cabochon d'une touche : le dessin de la touche du clavier ou du bouton de la souris (pack Kenney), ou un cabochon
  // de texte pour ce qui n'a pas de dessin.
  import { glyphs, type Pad } from '../glyphs';

  let { label, pad = null }: { label: string; pad?: Pad } = $props();

  const shapes = $derived(glyphs(label, pad));
</script>

<span class="touches" aria-label={`Touche ${label}`}>
  {#each shapes as shape, i (i)}
    {#if 'svg' in shape}
      <span class="glyphe" data-glyphe={shape.name} aria-hidden="true">
        {@html shape.svg}
        {#if shape.suffix}<span class="suffixe">{shape.suffix}</span>{/if}
      </span>
    {:else}
      <span class="cap">{shape.text}</span>
    {/if}
  {/each}
</span>

<style>
  .touches {
    display: inline-flex;
    align-items: center;
  }

  /* Le glyphe prend la couleur du texte autour de lui. */
  .glyphe {
    position: relative;
    display: block;
    flex-shrink: 0;
    width: calc(3.4 * var(--u));
    height: calc(3.4 * var(--u));
  }

  /* Un double clic se dessine comme un clic : le chiffre fait la différence. */
  .suffixe {
    position: absolute;
    right: calc(-0.42 * var(--u));
    bottom: 0;
    font-family: var(--machine);
    font-size: calc(0.95 * var(--t));
    line-height: 1;
  }

  .glyphe :global(svg) {
    display: block;
    width: 100%;
    height: 100%;
  }

  /* Le repli : un cabochon de texte pour ce qui n'a pas de dessin. */
  .cap {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    min-width: calc(2.2 * var(--u));
    height: calc(2.2 * var(--u));
    padding: 0 calc(0.5 * var(--u));
    border: 1px solid var(--blanc-40);
    border-radius: var(--r-pastille);
    background: var(--blanc-16);
    font-family: var(--enseigne);
    font-weight: 700;
    font-size: calc(0.85 * var(--t));
    line-height: 1;
    text-transform: uppercase;
    color: var(--texte);
    white-space: nowrap;
  }
</style>
