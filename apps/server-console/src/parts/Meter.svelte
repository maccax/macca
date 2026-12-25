<!-- Une part, en trait fin. `loud` : au-delà de ce qui est raisonnable ; `bare` : au pied d'une case, sans le fond, et rien du tout quand la part est trop petite pour se lire. -->
<script lang="ts">
  let { share, loud = false, bare = false }: { share: number; loud?: boolean; bare?: boolean } = $props();
</script>

{#if !bare || share >= 0.03}<span class="track" class:bare><span class="fill" class:loud style:width="{Math.min(1, Math.max(0, share)) * 100}%"></span></span>{/if}

<style>
  .track { display: block; height: 4px; border-radius: 2px; background: var(--track); overflow: hidden; }
  .bare { position: absolute; inset: auto 12px 5px; height: 3px; background: transparent; }
  .fill { display: block; height: 100%; border-radius: 2px; background: var(--soft); transition: width 0.3s; }
  .bare .fill { background: var(--dim); margin-left: auto; }
  .fill.loud { background: var(--accent); }
</style>
