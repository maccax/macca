<script lang="ts">
  // Les commandes disponibles, en bas à droite : le cabochon de chaque touche et sa légende en enseigne, séparés par un
  // filet ; Échap (fermer) à part, en dernier.
  import type { Pad } from '../glyphs';
  import { t } from '../words.svelte';
  import Key from './Key.svelte';

  interface Control {
    /** Libellé littéral de la touche, déjà résolu. */
    key: string;
    action: string;
  }

  const {
    controls,
    closable = true,
    closeLabel = t('Close'),
    pad = null,
  }: { controls: Control[]; closable?: boolean; closeLabel?: string; pad?: Pad } = $props();
</script>

<div class="commandes" aria-label={t('Controls')}>
  {#each controls as control, i (i)}
    {#if i > 0}<span class="filet" aria-hidden="true"></span>{/if}
    <span class="paire">
      <Key label={control.key} {pad} />
      <span class="legende">{control.action}</span>
    </span>
  {/each}

  {#if closable}
    {#if controls.length > 0}<span class="filet" aria-hidden="true"></span>{/if}
    <span class="paire">
      <Key label="Esc" />
      <span class="legende">{closeLabel}</span>
    </span>
  {/if}
</div>

<style>
  .commandes {
    /* Fixe et pas déplaçable : un repère qui bouge n'en est plus un. */
    position: fixed;
    right: calc(3 * var(--u));
    bottom: calc(3 * var(--u));
    display: flex;
    align-items: center;
    /* Toutes les mesures à 0,85 de la base, cabochon compris : la barre reste légère avec cinq ou six touches. */
    gap: calc(1.25 * var(--u));
    padding: calc(0.5 * var(--u)) calc(1.2 * var(--u));
    background: var(--fond);
    border-radius: var(--r-controle);
    /* Purement informatif : rien ne se clique ici. */
    pointer-events: none;
  }

  .paire {
    display: flex;
    align-items: center;
    gap: calc(0.65 * var(--u));
  }

  /* Le cabochon, lettre et dessin compris. */
  .paire :global(.glyphe) {
    width: calc(3.4 * var(--u));
    height: calc(3.4 * var(--u));
  }

  .paire :global(.cap) {
    min-width: calc(2.2 * var(--u));
    height: calc(2.2 * var(--u));
    font-size: calc(0.85 * var(--t));
  }

  /* L'enseigne, comme le libellé d'un point d'interaction. */
  .legende {
    font-family: var(--enseigne2);
    font-style: italic;
    font-weight: 800;
    font-size: calc(1.35 * var(--t));
    letter-spacing: 0.01em;
    text-transform: uppercase;
    color: var(--blanc-78);
    white-space: nowrap;
  }

  .filet {
    width: 1px;
    height: calc(1.7 * var(--u));
    background: var(--blanc-16);
  }
</style>
