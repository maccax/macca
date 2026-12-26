<!-- Pourquoi le serveur consomme : le temps des scripts et ce qui part aux joueurs, ressource par ressource, puis la ligne et l'événement en cause. -->
<script lang="ts">
  import Chart from '../parts/Chart.svelte';
  import Icon from '../parts/Icon.svelte';
  import Meter from '../parts/Meter.svelte';
  import Why from '../parts/Why.svelte';
  import { BUDGET, reasons, total, weight } from '../lib/heavy';
  import { bytes, clock, millis, percent } from '../lib/format';
  import { latest, server } from '../lib/link.svelte';
  import { say, type Key } from '../lib/texts';
  import type { Resource } from '../lib/types';
  import { go, view } from '../lib/view.svelte';

  type Column = 'name' | 'mean' | 'longest' | 'memory' | 'sent' | 'errors';
  type Only = 'all' | 'look' | 'stopped';
  const columns: [Column, Key, Key?][] = [['name', 'name'], ['mean', 'mean', 'mean_help'], ['longest', 'longest', 'longest_help'], ['memory', 'memory'], ['sent', 'col_sent', 'sent_help'], ['errors', 'col_errors', 'errors_help']];

  let by = $state<Column | null>(null);
  let up = $state(false);
  let only = $state<Only>('all');
  /** Le doigt est sur le tableau : les nombres changent, les lignes ne bougent plus. */
  let held = $state(false);

  const now = $derived(latest());
  const looks = $derived(new Set(server.resources.filter((r) => reasons(r, now).length).map((r) => r.name)));
  const stopped = $derived(server.resources.filter((r) => r.state !== 'started').length);
  const kept = $derived(server.resources.filter((r) => only === 'all' || (only === 'look' ? looks.has(r.name) : r.state !== 'started')));

  function sorted(all: Resource[]): string[] {
    const list = [...all];
    if (by === 'name') list.sort((a, b) => a.name.localeCompare(b.name));
    else if (by) list.sort((a, b) => (b[by as 'mean'] - a[by as 'mean']) || a.name.localeCompare(b.name));
    // Sans choix : ce qui pèse d'abord, les erreurs avant le reste, les arrêtées à la fin.
    else list.sort((a, b) => Number(b.state === 'started') - Number(a.state === 'started') || Number(looks.has(b.name)) - Number(looks.has(a.name)) || weight(b, now) - weight(a, now) || a.name.localeCompare(b.name));
    return (up ? list.reverse() : list).map((r) => r.name);
  }
  let places = $state<string[]>([]);
  let asked = '';
  $effect(() => {
    const names = sorted(kept);
    const ask = `${by} ${up} ${only}`;
    // Tant que le doigt est là, l'ordre reste, sauf s'il vient d'en demander un autre, ou si une ressource arrive ou s'en va.
    if (held && ask === asked && names.length === places.length && names.every((n) => places.includes(n))) return;
    asked = ask;
    places = names;
  });
  const rows = $derived.by(() => {
    const all = new Map(kept.map((r) => [r.name, r]));
    return places.map((n) => all.get(n)).filter((r) => r !== undefined);
  });

  const chosen = $derived(server.resources.find((r) => r.name === view.item) ?? server.resources.find((r) => r.name === places[0]));
  /** La seule ligne où Tab s'arrête ; de là, les flèches vont aux autres. */
  const stop = $derived(Math.max(0, rows.findIndex((r) => r.name === chosen?.name)));
  function sort(c: Column) {
    if (by === c) up = !up;
    else [by, up] = [c, false];
  }
  function key(e: KeyboardEvent, i: number) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      go('resources', rows[i].name);
    } else if (step && rows[i + step]) {
      e.preventDefault();
      go('resources', rows[i + step].name);
      ((e.currentTarget as HTMLElement).parentElement?.children[i + step] as HTMLElement).focus();
    }
  }

  const all = $derived(total(now));
  const parts = $derived(now ? ([['by_resources', now.sent.resources], ['by_game', now.sent.game], ['by_files', now.sent.files]] as [Key, number][]) : []);
  const busy = $derived(now ? server.numbers.map((n) => n.busy) : []);
  const top = $derived(Math.max(1, ...busy));
</script>

<div class="head">
  <h1>{say('resources')}</h1>
  <span class="soft">{say('started_n', server.resources.length - stopped)}{stopped ? `, ${say('stopped_n', stopped)}` : ''}</span>
</div>

<div class="two">
  <section class="plate load">
    <div class="label">{say('scripts')}</div>
    <p class="big"><b>{now ? percent(now.busy) : '–'}</b><span class="dim">{say('of_time')}</span></p>
    <Chart title={say('scripts')} points={busy} max={top} limit={{ at: 1, text: percent(1) }} read={(v) => percent(v)} at={(i) => clock(server.numbers[i].at, true)} />
    <p class="dim note">{now ? say('busy_note', millis(now.longest)) : say('off_note')}</p>
  </section>
  <section class="plate">
    <div class="label">{say('sent')}</div>
    <p class="big"><b>{now ? say('per_second', bytes(all)) : '–'}</b></p>
    <div class="stack" class:none={!all} aria-hidden="true">{#each parts as [k, n], i (k)}<span class="part{i}" style:flex-grow={n / (all || 1)}></span>{/each}</div>
    <dl>{#each parts as [k, n], i (k)}<div><dt><span class="key part{i}"></span>{say(k)}</dt><dd class="num">{say('per_second', bytes(n))}</dd><dd class="num dim">{percent(n / (all || 1))}</dd></div>{/each}</dl>
  </section>
</div>

<div class="list">
  <section class="plate table">
    <div class="choices" role="group" aria-label={say('resources')}>
      {#each [['all', 'all', server.resources.length], ['look', 'to_look', looks.size], ['stopped', 'stopped_ones', stopped]] as [o, k, n] (o)}
        <button aria-pressed={only === o} onclick={() => (only = o as Only)}>{say(k as Key)}<span class="num">{n}</span></button>
      {/each}
    </div>
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <table onpointerenter={() => (held = true)} onpointerleave={() => (held = false)}>
      <thead>
        <tr>
          {#each columns as [c, k, help] (c)}
            <th class={c} aria-sort={by === c ? (up ? 'ascending' : 'descending') : undefined}>
              <button onclick={() => sort(c)} title={help && say(help)}>{say(k)}<span class="way" class:up class:on={by === c}><Icon name="down" size={14} /></span></button>
            </th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#each rows as r, i (r.name)}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <tr class:on={chosen?.name === r.name} class:off={r.state !== 'started'} tabindex={i === stop ? 0 : -1} onclick={() => go('resources', r.name)} onkeydown={(e) => key(e, i)}>
            <td class="name"><span class="dot" class:look={looks.has(r.name)} class:none={!looks.has(r.name)}></span>{r.name}</td>
            {#if r.state === 'started'}
              <td class="mean num"><span>{millis(r.mean)}</span><Meter bare share={r.mean / BUDGET} loud={r.mean > BUDGET / 4} /></td>
              <td class="longest num" class:loud={r.longest > BUDGET}>{millis(r.longest)}</td>
              <td class="memory num">{bytes(r.memory)}</td>
              <td class="sent num"><span>{bytes(r.sent)}</span><Meter bare share={r.sent / (all || 1)} loud={r.sent > all / 3} /></td>
              <td class="errors num" class:loud={r.errors > 0}>{r.errors || ''}</td>
            {:else}
              <!-- Autant de cases que les autres, jamais une case large : sur un téléphone, les colonnes cachées reviendraient avec elle. -->
              <td class="mean note" class:loud={r.state === 'failed'}>{say(r.state === 'failed' ? 'state_failed' : 'state_stopped')}</td>
              {#each ['longest', 'memory', 'sent', 'errors'] as c (c)}<td class={c}></td>{/each}
            {/if}
          </tr>
        {/each}
      </tbody>
    </table>
    {#if !rows.length}<p class="dim empty">{say('none')}</p>{/if}
  </section>
  {#if chosen}<Why r={chosen} />{/if}
</div>

<style>
  .head { display: flex; align-items: baseline; gap: 14px; min-height: 48px; }
  .two { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; }
  .load { display: flex; flex-direction: column; }
  .big { display: flex; align-items: baseline; gap: 12px; margin: 14px 0 12px; }
  .big b { font: 700 var(--size-section) / 1 var(--font-title); }
  .two .note { margin-top: 10px; }
  .stack { display: flex; gap: 2px; height: 14px; margin: 18px 0 16px; }
  .stack span { flex: 0 1 0; min-width: 3px; border-radius: 3px; transition: flex-grow 0.3s; }
  .stack.none { border-radius: 3px; background: var(--raised); }
  .stack.none span { display: none; }
  .part0 { background: var(--ink); }
  .part1 { background: var(--dim); }
  .part2 { background: var(--slash); }
  dl { margin: 0; }
  dl div { display: grid; grid-template-columns: 1fr auto 56px; gap: 12px; padding: 7px 0; border-top: 1px solid var(--line); }
  dl div:first-child { border-top: 0; }
  dt { display: flex; align-items: center; gap: 10px; color: var(--soft); }
  dd { margin: 0; text-align: right; }
  .key { width: 11px; height: 11px; border-radius: 3px; flex: none; }

  .list { display: grid; grid-template-columns: minmax(0, 1fr) 400px; gap: 16px; align-items: start; }
  .table { padding: 14px 10px 8px; }
  .choices { margin: 0 0 10px 6px; }
  table { width: 100%; border-collapse: separate; border-spacing: 0; table-layout: fixed; }
  th { padding: 0; font-weight: 400; }
  th button { display: inline-flex; align-items: center; gap: 4px; width: 100%; height: 38px; padding: 0 12px; justify-content: flex-end; font: 600 14px/1 var(--font-label); color: var(--dim); border-radius: var(--radius-small); white-space: nowrap; }
  th button:hover { color: var(--ink); }
  th.name button { justify-content: flex-start; padding-left: 33px; }
  th[aria-sort] button { color: var(--ink); }
  .way { opacity: 0; display: inline-flex; margin-right: -4px; }
  .way.on { opacity: 1; }
  .way.on.up { transform: rotate(180deg); }
  th.name { width: 30%; }
  th.errors { width: 92px; }
  td { position: relative; height: 46px; padding: 0 12px; border-top: 1px solid var(--line); text-align: right; white-space: nowrap; }
  td.num { color: var(--soft); }
  td.name { text-align: left; font-weight: 500; overflow: hidden; text-overflow: ellipsis; }
  td.name .dot { margin-right: 12px; }
  .dot.none { background: transparent; }
  td.loud { color: var(--accent); }
  tbody tr { cursor: pointer; }
  tbody tr:hover td { background: var(--raised); }
  tbody tr.on td { background: var(--raised); }
  tbody tr td:first-child { border-radius: var(--radius-small) 0 0 var(--radius-small); }
  tbody tr td:last-child { border-radius: 0 var(--radius-small) var(--radius-small) 0; }
  tbody tr.off td { color: var(--dim); }
  tbody tr:focus-visible { outline-offset: -2px; border-radius: var(--radius-small); }
  .empty { padding: 18px 33px; border-top: 1px solid var(--line); }

  @media (max-width: 1280px) { .list { grid-template-columns: minmax(0, 1fr); } .list :global(.why) { grid-row: 1; z-index: 1; top: 12px; max-height: 45vh; } }
  @media (max-width: 860px) { .two { grid-template-columns: minmax(0, 1fr); } }
  @media (max-width: 760px) { .memory, .longest, .errors { display: none; } th.name { width: 40%; } .table { padding: 12px 4px 4px; } td { padding: 0 8px; } th button { padding: 0 8px; } .way:not(.on) { display: none; } }
</style>
