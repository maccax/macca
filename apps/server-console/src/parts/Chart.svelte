<!-- Une courbe dans le temps : celle d'avant en pointillé, une limite s'il y en a une, et la valeur sous le doigt. Aux flèches du clavier aussi. -->
<script lang="ts">
  interface Props {
    /** Ce que c'est, pour qui ne voit pas la courbe. */
    title: string;
    points: (number | null)[];
    before?: (number | null)[];
    max: number;
    limit?: { at: number; text: string };
    /** La plus petite hauteur ; la courbe prend toute la place qu'on lui laisse. */
    least?: number;
    read: (value: number) => string;
    /** L'heure d'un point. */
    at: (index: number) => string;
    marks?: { at: number; text: string }[];
    /** Dans une courbe encore vide : ce qui va s'y passer. */
    note?: string;
  }
  let { title, points, before = [], max, limit, least = 92, read, at, marks = [], note = '' }: Props = $props();

  const HEAD = 10;
  /** Ce que prennent « maintenant » et l'heure d'à côté : une heure plus proche du bord ne s'écrit pas. */
  const EDGE = 124;
  let width = $state(600);
  let height = $state(120);
  let picked = $state<number | null>(null);
  const foot = $derived(marks.length ? 24 : 6);
  const last = $derived(Math.max(1, points.length - 1));
  const x = (i: number) => (i * width) / last;
  const y = (v: number) => HEAD + (height - HEAD - foot) * (1 - Math.min(v, max) / max);

  /** Un trait par suite de points connus : un serveur arrêté laisse un trou. */
  function path(all: (number | null)[]): string {
    let out = '';
    let pen = false;
    all.forEach((v, i) => {
      if (v !== null) out += `${pen ? 'L' : 'M'}${x(i).toFixed(1)} ${y(v).toFixed(1)}`;
      pen = v !== null;
    });
    return out;
  }
  function area(all: (number | null)[]): string {
    let out = '';
    let from = -1;
    for (let i = 0; i <= all.length; i++) {
      const v = all[i] ?? null;
      if (v !== null && from < 0) from = i;
      if (v === null && from >= 0) {
        const run = all.slice(from, i).map((p, k) => `L${x(from + k).toFixed(1)} ${y(p!).toFixed(1)}`);
        out += `M${x(from).toFixed(1)} ${y(0)}${run.join('')}L${x(i - 1).toFixed(1)} ${y(0)}Z`;
        from = -1;
      }
    }
    return out;
  }
  const end = $derived(points.findLastIndex((p) => p !== null));
  const shown = $derived(picked === null ? null : { i: picked, now: points[picked] ?? null, then: before[picked] ?? null });

  function point(e: PointerEvent) {
    const box = (e.currentTarget as Element).getBoundingClientRect();
    picked = Math.round(((e.clientX - box.left) / box.width) * last);
  }
  function key(e: KeyboardEvent) {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (!step) return;
    e.preventDefault();
    picked = Math.min(last, Math.max(0, (picked ?? last) + step));
  }
</script>

<div class="chart" bind:clientWidth={width} bind:clientHeight={height} style:min-height="{least}px">
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <svg {width} {height} role="img" aria-label={title} tabindex="0" onpointermove={point} onpointerleave={() => (picked = null)} onkeydown={key} onblur={() => (picked = null)}>
    <path class="base" d="M0 {y(0)}H{width}" />
    {#if limit}
      <path class="limit" d="M0 {y(limit.at)}H{width}" />
      <text x={width} y={y(limit.at) - 6} text-anchor="end">{limit.text}</text>
    {/if}
    <path class="area" d={area(points)} />
    <path class="then" d={path(before)} />
    <path class="now" d={path(points)} />
    {#each marks.filter((m) => m.at === last || x(m.at) < width - EDGE) as m (m.at)}
      <text x={x(m.at)} y={height - 4} text-anchor={m.at === 0 ? 'start' : m.at === last ? 'end' : 'middle'}>{m.text}</text>
    {/each}
    {#if shown}
      <path class="cursor" d="M{x(shown.i)} {HEAD}V{y(0)}" />
      {#if shown.now !== null}<circle cx={x(shown.i)} cy={y(shown.now)} r="5" />{/if}
    {:else if end >= 0}
      <circle cx={x(end)} cy={y(points[end]!)} r="5" />
    {/if}
  </svg>
  {#if note}<p class="young dim">{note}</p>{/if}
  {#if shown}
    <div class="tip" style:left="{Math.min(Math.max(x(shown.i), 60), width - 60)}px">
      <b>{shown.now === null ? '–' : read(shown.now)}</b>
      <span>{at(shown.i)}{shown.then === null ? '' : ` (${read(shown.then)})`}</span>
    </div>
  {/if}
</div>

<style>
  .chart { position: relative; flex: 1; }
  svg { position: absolute; inset: 0; overflow: visible; touch-action: pan-y; }
  path { fill: none; }
  .base { stroke: var(--line); }
  .limit { stroke: var(--faint); stroke-dasharray: 2 5; }
  .area { fill: var(--raised); }
  .then { stroke: var(--faint); stroke-width: 1.5; stroke-dasharray: 4 4; }
  .now { stroke: var(--ink); stroke-width: 2; stroke-linejoin: round; }
  .cursor { stroke: var(--dim); }
  circle { fill: var(--ink); stroke: var(--plate); stroke-width: 2; }
  text { font: 14px var(--font-text); fill: var(--dim); }
  .tip {
    position: absolute; top: -8px; transform: translate(-50%, -100%); display: grid; justify-items: center; padding: 7px 12px; border-radius: var(--radius-small);
    background: var(--raised); border: 1px solid var(--raised-edge); font-size: var(--size-note); line-height: 1.35; white-space: nowrap; pointer-events: none; z-index: 2;
  }
  .young { position: absolute; inset: 0; display: grid; place-items: center; margin: 0; padding: 0 16px; text-align: center; pointer-events: none; }
  .tip b { font-weight: 600; }
  .tip span { color: var(--dim); }
</style>
