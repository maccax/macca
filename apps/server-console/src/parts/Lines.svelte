<!-- Des lignes de la console. Toujours du texte : ce qu'un script ou un pseudo contient ne devient jamais une page. -->
<script lang="ts">
  import { clock } from '../lib/format';
  import type { Line } from '../lib/types';
  let { lines }: { lines: Line[] } = $props();
</script>

{#each lines as l (l.id)}
  <div class="l {l.level}"><time>{clock(l.at, true)}</time><span class="from">{l.from}</span><span class="text">{l.level === 'typed' ? '› ' : ''}{l.text}</span></div>
{/each}

<style>
  .l { display: grid; grid-template-columns: 74px 132px minmax(0, 1fr); gap: 0 12px; font: 14px/1.75 var(--font-code); color: var(--soft); }
  time, .from { color: var(--dim); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .text { white-space: pre-wrap; overflow-wrap: anywhere; }
  .typed .text { color: var(--ink); font-weight: 500; }
  .alert .text { color: var(--accent); }
  .error .text, .error .from { color: var(--red); }
  @media (max-width: 760px) { .l { grid-template-columns: 70px minmax(0, 1fr); } .from { display: none; } }
</style>
