<!-- Tout va bien, ou quoi regarder d'abord. -->
<script lang="ts">
  import Announce from '../parts/Announce.svelte';
  import Chart from '../parts/Chart.svelte';
  import Icon from '../parts/Icon.svelte';
  import Lines from '../parts/Lines.svelte';
  import Meter from '../parts/Meter.svelte';
  import Restart from '../parts/Restart.svelte';
  import { bytes, clock, millis, percent, since, when } from '../lib/format';
  import { reasons, total, weight } from '../lib/heavy';
  import { afar, alive, ask, can, latest, may, mayQuit, players, server } from '../lib/link.svelte';
  import { pending } from '../lib/order.svelte';
  import { say, type Key } from '../lib/texts';
  import { link, time } from '../lib/view.svelte';

  let announcing = $state(false);
  const now = $derived(latest());
  /** 0 : personne ne l'a encore dit. */
  const slots = $derived(server.status.slots ?? server.numbers.at(-1)?.max ?? 0);
  const s = $derived(server.status);
  const on = $derived(alive());
  const looks = $derived((on ? server.resources : []).map((r) => ({ r, why: reasons(r, now) })).filter((l) => l.why.length).sort((a, b) => weight(b.r, now) - weight(a.r, now)));
  const crash = $derived(server.deeds.find((d) => d.what === 'crash' && time.now - d.at < 86_400_000));
  /** Il s'est arrêté seul, et il attend quelqu'un. */
  const held = $derived.by(() => {
    // Seulement ce qui fait tourner ou s'arrêter le serveur : une entrée, une heure changée ou un mot de passe faux ne cachent pas pourquoi il attend.
    const what = s.state === 'stopped' ? server.deeds.find((d) => ['start', 'restart', 'stop', 'planned', 'crash', 'stuck', 'frozen', 'settings', 'gave_up'].includes(d.what))?.what : undefined;
    return what === 'settings' || what === 'gave_up' ? what : undefined;
  });
  /** Le pare-feu de Windows ferme la porte aux joueurs, ou seulement aux fichiers. */
  const shut = $derived(on && s.shut?.length ? (s.shut.includes('UDP') ? 'shut' : 'shut_files') : undefined);
  const errors = $derived(server.resources.reduce((n, r) => n + r.errors, 0));
  /** Un chiffre, ou un trait quand il n'y a rien à mesurer. */
  const or = (text: string) => (now ? text : '–');
  const worst = $derived(server.resources.reduce((a, r) => (r.errors > (a?.errors ?? 0) ? r : a), undefined as (typeof server.resources)[number] | undefined));

  // Un point toutes les dix minutes, et maintenant ; la veille aux mêmes heures. Les heures rondes écrites dessous, assez loin des bords pour ne toucher personne.
  const points = $derived([...server.day.today.slice(1), now?.players ?? null]);
  const before = $derived([...server.day.before.slice(1), server.day.today[0] ?? null]);
  const known = (all: (number | null)[]) => all.filter((p) => p !== null).length;
  const hour = (i: number) => time.now - (points.length - 1 - i) * 600_000;
  const marks = $derived.by(() => {
    const out: { at: number; text: string }[] = [];
    for (let i = 6; i < points.length - 6; i++) {
      const d = new Date(hour(i));
      if (d.getHours() % 6 === 0 && d.getMinutes() < 10) out.push({ at: i, text: `${d.getHours()}\u00a0h` });
    }
    return [...out, { at: points.length - 1, text: say('now') }];
  });
</script>

<div class="head">
  <h1>{s.name}</h1>
  <span class="dot {s.state === 'running' ? 'good' : s.state === 'stuck' ? 'bad' : ''}"></span>
  <span class="soft">{say(s.state as Key, since(s.since, time.now))}</span>
  {#if s.version}<span class="dim">{say(`version_${s.mark ?? 'none'}` as Key, s.version)}</span>{/if}
  <span class="acts">
    {#if on || s.state === 'starting'}
      {#if s.state === 'running' && can('announce') && may('announce')}<button class="button main" onclick={() => (announcing = true)}><Icon name="announce" />{say('announce')}</button>{/if}
      {#if mayQuit()}
        <button class="button" onclick={() => (pending.server = 'restart')}><Icon name="restart" />{say('restart')}</button>
        <button class="button" onclick={() => (pending.server = 'stop')}><Icon name="power" />{say('stop')}</button>
      {/if}
    {:else if mayQuit()}
      <button class="button main" disabled={s.state !== 'stopped'} onclick={() => ask({ do: 'start' })}><Icon name="play" />{say('start')}</button>
    {/if}
  </span>
</div>

<div class="wide">
  <section class="plate people">
    <div class="label">{say('players')}</div>
    <div class="count">
      <b>{players()}</b>
      <span class="soft">{#if slots}{say('of_slots', slots)}<br />{/if}<span class="dim">{now?.waiting ? say('waiting', now.waiting) : say('waiting_none')}</span></span>
      {#if known(before)}<span class="dim note then">{say('yesterday')}</span>{/if}
    </div>
    <Chart title={say('players')} {points} {before} note={known(points) < 2 && !known(before) ? say('day_young') : ''} max={(slots || 10) * 1.06} limit={slots ? { at: slots, text: say('slots', slots) } : undefined} read={(v) => String(Math.round(v))} at={(i) => clock(hour(i))} {marks} least={176} />
  </section>
  <section class="plate looks">
    <div class="label">{say('to_look')}</div>
    <ul>
      {#if shut}
        <li><span class="dot {shut === 'shut' ? 'bad' : 'look'}"></span><b>{say(shut, s.port ?? 0)}</b><small class="steady">{say(s.asked ? `port_${s.asked}` : `${shut}_note`)}</small>
          {#if !afar}<button class="button small act" disabled={s.state !== 'running' || s.asked === 'waiting'} onclick={() => ask({ do: 'open_port' })}><Icon name="shield" size={16} />{say('open_port')}</button>{/if}</li>
      {/if}
      {#if held}<li><span class="dot bad"></span><a href={held === 'settings' ? '#console' : '#journal'}>{say(held)}</a><small>{say(`${held}_note`)}</small></li>{/if}
      {#each looks.slice(0, 3) as { r, why } (r.name)}
        <li><span class="dot look"></span><a href={link('resources', r.name)}>{r.name}</a><small>{why.join(', ')}</small></li>
      {/each}
      {#if crash}<li><span class="dot look"></span><a href="#journal">{say('crashed', when(crash.at))}</a><small>{say(on ? 'crashed_note' : 'crashed_why')}</small></li>{/if}
      {#if s.newer}<li><span class="dot info"></span><b>{say(`newer_${s.newer_mark ?? 'latest'}` as Key, s.newer)}</b><small>{say(s.mark === 'recommended' ? 'newer_kept' : 'newer_note', s.version)}</small></li>{/if}
      {#if !looks.length && !crash && !held && !s.newer && !shut}<li><span class="dot good"></span><b>{say('nothing_to_look')}</b></li>{/if}
    </ul>
  </section>
</div>

<div class="four">
  <a class="plate tile" href="#resources"><span class="label">{say('scripts')}</span><b>{or(percent(now?.busy ?? 0))}</b><Meter share={now?.busy ?? 0} loud={(now?.busy ?? 0) > 0.8} /><span class="dim note">{say('of_time')}</span></a>
  <a class="plate tile" href="#resources"><span class="label">{say('sent')}</span><b>{or(say('per_second', bytes(total(now))))}</b><Meter share={(now?.sent.resources ?? 0) / (total(now) || 1)} /><span class="dim note">{now && !now.players ? say('nobody_in') : say('by_resources_share', percent((now?.sent.resources ?? 0) / (total(now) || 1)))}</span></a>
  <div class="plate tile"><span class="label">{say('network')}</span><b>{now?.players ? `${Math.round(now.trip)}\u00a0ms` : '–'}</b><Meter share={(now?.trip ?? 0) / 200} loud={(now?.trip ?? 0) > 150} /><span class="dim note">{now && !now.players ? say('nobody_in') : say('lost_packets', percent(now?.lost ?? 0, 1))}</span></div>
  <div class="plate tile"><span class="label">{say('errors')}</span><b>{errors}</b><Meter share={errors ? (worst?.errors ?? 0) / errors : 0} loud={errors > 0} /><span class="dim note">{errors && worst ? say('mostly_in', worst.name) : say('since_day')}</span></div>
</div>

<div class:wide={can('schedule')}>
  <section class="plate last">
    <div class="top"><span class="label">{say('console')}</span><a href="#console">{say('find_open')}</a></div>
    <div class="tail"><Lines lines={server.lines.slice(-6)} /></div>
  </section>
  {#if can('schedule')}<Restart />{/if}
</div>
{#if announcing}<Announce done={() => (announcing = false)} />{/if}

<style>
  .head { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; min-height: 48px; }
  .acts { display: flex; gap: 10px; margin-left: auto; }
  .wide { display: grid; grid-template-columns: minmax(0, 1fr) 380px; gap: 16px; }
  .people { display: flex; flex-direction: column; }
  .count { display: flex; align-items: flex-end; gap: 14px; margin: 14px 0 18px; line-height: 1.35; }
  .count b { font: 800 var(--size-hero) / 0.86 var(--font-title); }
  .then { margin-left: auto; }
  ul { margin: 6px 0 0; padding: 0; list-style: none; }
  li { display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: center; gap: 3px 12px; padding: 13px 0; border-top: 1px solid var(--line); }
  li:first-child { border-top: 0; }
  li a, li b { color: var(--ink); font-weight: 500; overflow-wrap: anywhere; }
  .act { grid-column: 2; justify-self: start; margin-top: 8px; }
  small { grid-column: 2; font-size: var(--size-note); color: var(--dim); line-height: 1.4; }
  /* D'une réponse à l'autre, le bouton reste sous le doigt. */
  .steady { min-height: 2lh; }
  .four { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 16px; }
  .tile { display: grid; gap: 12px; color: inherit; font-weight: 400; align-content: start; }
  .tile:hover { text-decoration: none; }
  a.tile:hover { background: var(--raised); }
  .tile b { font: 700 var(--size-section) / 1 var(--font-title); white-space: nowrap; }
  .last { padding-bottom: 16px; }
  .top { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; }
  .tail { height: 152px; overflow: hidden; display: flex; flex-direction: column; justify-content: flex-end; }
  @media (max-width: 1180px) { .wide { grid-template-columns: minmax(0, 1fr); } .four { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
  @media (max-width: 760px) { .acts { margin-left: 0; width: 100%; } .acts :global(.button) { flex: 1; } .then { display: none; } }
</style>
