<!-- Des lignes de la console. Toujours du texte : ce qu'un script ou un pseudo contient ne devient jamais une page. -->
<script lang="ts">
  import { clock, day } from '../lib/format';
  import type { Line } from '../lib/types';
  let { lines }: { lines: Line[] } = $props();
  // Un calcul, pas une date : il y a deux mille lignes.
  const zone = new Date().getTimezoneOffset() * 60_000;
  const night = (at: number) => Math.floor((at - zone) / 86_400_000);
</script>

{#each lines as l, i (l.id)}
  {#if night(l.at) !== night(i ? lines[i - 1].at : Date.now())}<div class="day">{day(l.at)}</div>{/if}
  <div class="l {l.level}"><time>{clock(l.at, true)}</time><span class="from">{l.from}</span><span class="text">{l.level === 'typed' ? '› ' : ''}{l.text}</span></div>
{/each}

<style>
  .l { display: grid; grid-template-columns: 74px 132px minmax(0, 1fr); gap: 0 12px; font: 14px/1.75 var(--font-code); color: var(--soft); }
  .day { padding: 8px 0 4px; font: 600 14px/1.4 var(--font-label); color: var(--dim); }
  time, .from { color: var(--dim); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .text { white-space: pre-wrap; overflow-wrap: anywhere; }
  .typed .text { color: var(--ink); font-weight: 500; }
  .alert .text { color: var(--accent); }
  .error .text, .error .from { color: var(--red); }
  @media (max-width: 760px) { .l { grid-template-columns: 70px minmax(0, 1fr); } .from { display: none; } }
</style>
