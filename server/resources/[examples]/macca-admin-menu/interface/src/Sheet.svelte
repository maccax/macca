<script lang="ts">
  // La fiche des développeurs, à droite, sous les étoiles et l'argent du jeu : des blocs d'un titre et de quelques lignes, tels que le Lua les donne.
  export interface Block {
    title: string;
    lines: string[];
  }

  const { blocks }: { blocks: Block[] } = $props();
</script>

{#if blocks.length > 0}
  <div class="fiche">
    {#each blocks as block (block.title)}
      <section>
        <h2>{block.title}</h2>
        {#each block.lines as line, i (i)}<p>{line}</p>{/each}
      </section>
    {/each}
  </div>
{/if}

<style>
  .fiche {
    position: fixed;
    top: calc(22vh + var(--marge-sure) * 100vh);
    right: calc(3.2 * var(--u) + var(--marge-sure) * 100vw);
    display: flex;
    flex-direction: column;
    gap: calc(1 * var(--u));
    min-width: calc(30 * var(--u));
    padding: calc(1.1 * var(--u)) calc(1.4 * var(--u));
    background: var(--fond);
    border-radius: var(--r-controle);
    pointer-events: none;
  }

  h2 {
    margin: 0 0 calc(0.3 * var(--u));
    font-family: var(--enseigne2);
    font-style: italic;
    font-weight: 800;
    font-size: calc(1.1 * var(--t));
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--blanc-62);
  }

  p {
    margin: 0;
    font-family: var(--machine);
    font-size: calc(1.3 * var(--t));
    line-height: 1.5;
    white-space: nowrap;
    color: var(--texte);
  }
</style>
