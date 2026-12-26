<!-- Les joueurs : qui est là, qui est déjà venu, qui est banni ; et pour chacun, son histoire et trois gestes. -->
<script lang="ts">
  import { untrack } from 'svelte';
  import Icon from '../parts/Icon.svelte';
  import Sanction from '../parts/Sanction.svelte';
  import type { IconName } from '../lib/icons';
  import { number, signed, since, when } from '../lib/format';
  import { can, latest, list, may, one, server, whose } from '../lib/link.svelte';
  import { say, type Key } from '../lib/texts';
  import type { Found, One, Past, Player } from '../lib/types';
  import { go, time, view } from '../lib/view.svelte';

  type Only = 'online' | 'gone' | 'banned';
  let only = $state<Only>('online');
  let filter = $state('');
  /** Le joueur est pris à l'ouverture : la liste peut bouger pendant qu'on écrit la raison. */
  let doing = $state<{ what: 'warn' | 'kick' | 'ban' | 'unban'; player: Player } | null>(null);
  let copied = $state(false);
  const words = $derived(filter.trim().toLowerCase());
  const tabs = $derived((['online', 'gone', 'banned'] as const).filter((o) => o !== 'gone' || can('history')));

  // Ceux qui sont là arrivent tout seuls. Les autres, des milliers peut-être, se cherchent chez le serveur.
  let away = $state<{ gone: Found | null; banned: Found | null; asked: boolean }>({ gone: null, banned: null, asked: false });
  // Une réponse plus lente que la suivante ne la remplace pas, même pour les mêmes mots.
  let turn = 0;
  async function look() {
    const mine = ++turn;
    const [gone, banned] = await Promise.all([can('history') ? list('gone', words) : null, list('banned', words)]);
    if (mine === turn) away = { gone, banned, asked: true };
  }
  $effect(() => {
    void words;
    const wait = setTimeout(look, 200);
    return () => clearTimeout(wait);
  });
  // Une décision se voit aussitôt ; les arrivées et les départs, sans interroger le serveur à chacun.
  $effect(() => {
    if (server.decided) untrack(() => void look());
  });
  let late = 0;
  $effect(() => {
    if (server.moves && !late) late = window.setTimeout(() => { late = 0; void look(); }, 5_000);
  });
  $effect(() => () => clearTimeout(late));

  const online = $derived(server.online.filter((p) => !words || p.name.toLowerCase().includes(words) || p.who?.split(':')[1].startsWith(words) || p.who?.startsWith(words) || String(p.id) === words));
  const rows = $derived(only === 'online' ? online : (away[only]?.list ?? []));
  const count = (o: Only) => (o === 'online' ? online.length : away[o]?.count);

  // Sans choix, le premier de la liste ; il reste ouvert même quand il s'en va.
  let first = $state('');
  $effect(() => {
    if (!first && rows.length) first = whose(rows[0]);
  });
  const item = $derived(view.item || first);
  /** La seule ligne où Tab s'arrête ; de là, les flèches vont aux autres. */
  const stop = $derived(Math.max(0, rows.findIndex((p) => whose(p) === item)));
  let told = $state<{ who: string; found: One } | null>(null);
  let opened = 0;
  $effect(() => {
    void server.decided;
    const who = item;
    if (!who.includes(':') || !can('history')) return;
    const mine = ++opened;
    void one(who).then((found) => { if (found && mine === opened) told = { who, found }; });
  });
  const story = $derived(told?.who === item ? told.found : undefined);
  const chosen = $derived<Player | undefined>([...server.online, ...(away.banned?.list ?? []), ...(away.gone?.list ?? [])].find((p) => whose(p) === item) ?? story?.player ?? (story?.past.length ? { name: '', who: item } : undefined));
  // Fini depuis que la page l'a lu, il ne tient plus personne dehors.
  const ban = $derived([chosen?.banned, story?.banned].find((b) => b && (!b.until || b.until > time.now)));
  const macca = $derived(chosen?.who?.startsWith('macca:') ? chosen.who : undefined);
  const running = $derived(server.status.state === 'running');

  const icons: Record<Past['what'], IconName> = { warned: 'info', kicked: 'leave', banned: 'alert', unbanned: 'check' };
  const HOUR = 3_600_000;
  const played = (p: Player) => {
    const all = (p.played ?? 0) + (p.id === undefined ? 0 : time.now - (p.since ?? time.now));
    return all < HOUR ? `${Math.max(0, Math.round(all / 60_000))}\u00a0min` : `${number(all / HOUR)}\u00a0h`;
  };
  /** Combien de temps : un ban seulement. */
  const length = (h: Past) => (h.what === 'banned' ? `, ${h.until ? since(h.at, h.until) : say('for_good').toLowerCase()}` : '');
  const act = (what: NonNullable<typeof doing>['what']) => (doing = { what, player: { ...chosen!, banned: ban } });
  function copy() {
    void navigator.clipboard.writeText(chosen!.who!).then(() => {
      copied = true;
      setTimeout(() => (copied = false), 1500);
    });
  }
  function key(e: KeyboardEvent, i: number) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key] ?? (e.key === 'Enter' ? 0 : undefined);
    if (step === undefined || !rows[i + step]) return;
    e.preventDefault();
    go('players', whose(rows[i + step]));
    ((e.currentTarget as HTMLElement).parentElement?.children[i + step] as HTMLElement).focus();
  }
</script>

<div class="head">
  <h1>{say('players')}</h1>
  <span class="soft">{say('online_n', server.online.length)}{latest()?.waiting ? `, ${say('waiting_n', latest()!.waiting)}` : ''}</span>
  <label class="field filter"><Icon name="search" size={16} /><input bind:value={filter} placeholder={say('player_filter')} aria-label={say('player_filter')} spellcheck="false" /></label>
  <div class="choices">
    {#each tabs as o (o)}<button aria-pressed={only === o} onclick={() => ([only, first] = [o, ''])}>{say(o)}<span class="num">{count(o) === undefined ? '' : number(count(o)!)}</span></button>{/each}
  </div>
</div>

<div class="list">
  <section class="plate table">
    <table>
      <thead><tr>{#if only === 'online'}<th class="id">{say('col_id')}</th>{/if}<th class="name">{say('col_name')}</th><th>{say(only === 'online' ? 'col_since' : 'col_seen')}</th>{#if only === 'online'}<th class="trip">{say('network')}</th>{/if}{#if can('history')}<th class="played">{say('col_played')}</th>{/if}</tr></thead>
      <tbody>
        {#each rows as p, i (p.id ?? whose(p))}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <tr class:on={item === whose(p)} tabindex={i === stop ? 0 : -1} onclick={() => go('players', whose(p))} onkeydown={(e) => key(e, i)}>
            {#if only === 'online'}<td class="id num dim">{p.id}</td>{/if}
            <td class="name">{p.name || p.who}{#if p.banned}<span class="dot bad"></span>{/if}</td>
            <td class="num">{p.since === undefined ? '–' : only === 'online' ? since(p.since, time.now) : when(p.since)}</td>
            {#if only === 'online'}<td class="trip num" class:loud={(p.trip ?? 0) > 150}>{p.trip === undefined ? '–' : `${p.trip}\u00a0ms`}</td>{/if}
            {#if can('history')}<td class="played num">{p.first === undefined ? '–' : p.id !== undefined && p.first === p.since ? say('first_visit') : played(p)}</td>{/if}
          </tr>
        {/each}
      </tbody>
    </table>
    {#if !rows.length}<p class="dim empty">{only !== 'online' && !away[only] ? (away.asked ? say('no_answer') : '\u00a0') : say('nobody')}</p>{/if}
    {#if only !== 'online' && (count(only) ?? 0) > rows.length}<p class="dim empty">{say('latest_of', rows.length, number(count(only)!))}</p>{/if}
  </section>

  {#if chosen}
    <section class="plate one" aria-label={chosen.name}>
      <div>
        <div class="label">{chosen.id !== undefined ? say('player_n', chosen.id) : chosen.since === undefined ? say('never_came') : say('gone_since', when(chosen.since))}</div>
        <h2>{chosen.name || chosen.who}</h2>
        {#if chosen.who}<button class="id-button code" onclick={copy} title={say('copy')}>{macca ? `${macca.slice(0, 12)}…${macca.slice(-4)}` : chosen.who}<Icon name={copied ? 'check' : 'copy'} size={15} /></button>{/if}
      </div>
      {#if ban}
        <p class="ban"><b>{ban.until ? say('banned_until', when(ban.until)) : say('banned_for_good')}</b>{#if ban.reason}<br /><span class="soft">{ban.reason}</span>{/if}</p>
      {/if}
      <div class="acts">
        {#if chosen.id !== undefined}
          {#if can('warn') && may('warn')}<button class="button small" disabled={!running} onclick={() => act('warn')}>{say('warn')}</button>{/if}
          {#if may('kick')}<button class="button small" disabled={!running} onclick={() => act('kick')}>{say('kick')}</button>{/if}
        {/if}
        {#if ban}
          {#if may('unban')}<button class="button small" disabled={!running} onclick={() => act('unban')}>{say('unban')}</button>{/if}
        {:else if macca && may('ban')}<button class="button small" disabled={!running} onclick={() => act('ban')}>{say('ban')}</button>{/if}
      </div>
      {#if can('history')}
        <div>
          <div class="label">{say('what_happened')}</div>
          {#each story?.past ?? [] as h, i (i)}
            <div class="line"><Icon name={icons[h.what]} size={16} /><span><b title={h.by}>{say(`was_${h.what}` as Key, signed(h.by))}{length(h)}</b>{#if h.reason}<small>{h.reason}</small>{/if}</span><time class="dim note">{when(h.at)}</time></div>
          {/each}
          {#if chosen.first !== undefined}<div class="line"><Icon name="user" size={16} /><span><b>{say('first')}</b></span><time class="dim note">{when(chosen.first)}</time></div>{/if}
          {#if chosen.id !== undefined && !chosen.who}<p class="dim note">{say('no_identity')}</p>{/if}
        </div>
      {/if}
    </section>
  {/if}
</div>
{#if doing}<Sanction what={doing.what} player={doing.player} done={() => (doing = null)} />{/if}

<style>
  .head { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; min-height: 48px; }
  .filter { width: 280px; margin-left: auto; }
  .list { display: grid; grid-template-columns: minmax(0, 1fr) 400px; gap: 16px; align-items: start; }
  .table { padding: 14px 10px 8px; }
  table { width: 100%; border-collapse: separate; border-spacing: 0; table-layout: fixed; }
  th { height: 34px; padding: 0 12px; text-align: right; font: 600 14px/1 var(--font-label); color: var(--dim); white-space: nowrap; }
  td { height: 46px; padding: 0 12px; border-top: 1px solid var(--line); text-align: right; white-space: nowrap; }
  .id { width: 64px; text-align: left; }
  .name { width: 34%; text-align: left; }
  /* « première visite » y tient, même dans la fenêtre la plus étroite. */
  th:last-child { width: 132px; }
  td.name { font-weight: 500; overflow: hidden; text-overflow: ellipsis; }
  td.name .dot { margin-left: 10px; }
  td.num:not(.dim) { color: var(--soft); }
  td.num.loud { color: var(--accent); }
  tbody tr { cursor: pointer; }
  tbody tr:hover td, tbody tr.on td { background: var(--raised); }
  tbody tr td:first-child { border-radius: var(--radius-small) 0 0 var(--radius-small); }
  tbody tr td:last-child { border-radius: 0 var(--radius-small) var(--radius-small) 0; }
  tbody tr:focus-visible { outline-offset: -2px; border-radius: var(--radius-small); }
  .empty { padding: 18px 12px; border-top: 1px solid var(--line); }
  .one { display: grid; gap: 18px; align-content: start; position: sticky; top: 24px; max-height: calc(100vh - 48px); overflow: auto; }
  .one .label { margin-bottom: 12px; }
  h2 { overflow-wrap: anywhere; }
  .id-button { display: inline-flex; align-items: center; gap: 9px; margin-top: 10px; color: var(--dim); }
  .id-button:hover { color: var(--ink); }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; }
  .ban { padding: 12px 14px; border-radius: var(--radius-control); background: var(--sunken); border-left: 3px solid var(--red); }
  .line { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; gap: 12px; padding: 12px 0; border-top: 1px solid var(--line); color: var(--dim); }
  .label + .line { border-top: 0; padding-top: 0; }
  .line :global(svg) { margin-top: 3px; }
  .line b, .ban b { font-weight: 500; color: var(--ink); }
  small { display: block; font-size: var(--size-note); line-height: 1.4; }
  @media (max-width: 1280px) { .list { grid-template-columns: minmax(0, 1fr); } .one { grid-row: 1; z-index: 1; top: 12px; max-height: 45vh; } }
  @media (max-width: 760px) { .filter { width: 100%; margin: 0; } .trip, .id { display: none; } .name { width: 44%; } }
</style>
