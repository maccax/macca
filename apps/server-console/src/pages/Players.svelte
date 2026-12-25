<!-- Les joueurs : qui est là, qui est déjà venu, qui est banni ; et pour chacun, son histoire et trois gestes. -->
<script lang="ts">
  import Icon from '../parts/Icon.svelte';
  import Sanction from '../parts/Sanction.svelte';
  import type { IconName } from '../lib/icons';
  import { number, since, when } from '../lib/format';
  import { ask, latest, server } from '../lib/link.svelte';
  import { say, type Key } from '../lib/texts';
  import type { Past, Player } from '../lib/types';
  import { go, time, view } from '../lib/view.svelte';

  type Only = 'online' | 'gone' | 'banned';
  let only = $state<Only>('online');
  let filter = $state('');
  let doing = $state<'warn' | 'kick' | 'ban' | 'unban' | null>(null);
  let copied = $state(false);

  const words = $derived(filter.trim().toLowerCase());
  const of = (o: Only) => server.players.filter((p) => (o === 'banned' ? !!p.banned : o === 'online' ? p.id !== undefined : p.id === undefined));
  const rows = $derived(of(only).filter((p) => !words || p.name.toLowerCase().includes(words) || p.macca.includes(words) || String(p.id) === words));
  const chosen = $derived(server.players.find((p) => p.macca === view.item) ?? rows[0]);
  const past = $derived(chosen && server.pasts[chosen.macca]);
  $effect(() => {
    if (chosen && !server.pasts[chosen.macca]) void ask({ do: 'past', macca: chosen.macca });
  });

  const icons: Record<Past['what'], IconName> = { warned: 'info', kicked: 'leave', banned: 'alert', unbanned: 'check', first: 'user' };
  const hours = (p: Player) => (p.played < 60 ? `${Math.round(p.played)}\u00a0min` : `${number(p.played / 60)}\u00a0h`);
  function copy() {
    void navigator.clipboard.writeText(`macca:${chosen!.macca}`).then(() => {
      copied = true;
      setTimeout(() => (copied = false), 1500);
    });
  }
  function key(e: KeyboardEvent, i: number) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key] ?? (e.key === 'Enter' ? 0 : undefined);
    if (step === undefined || !rows[i + step]) return;
    e.preventDefault();
    go('players', rows[i + step].macca);
    ((e.currentTarget as HTMLElement).parentElement?.children[i + step] as HTMLElement).focus();
  }
</script>

<div class="head">
  <h1>{say('players')}</h1>
  <span class="soft">{say('online_n', latest()?.players ?? 0)}{latest()?.waiting ? `, ${say('waiting_n', latest()!.waiting)}` : ''}</span>
  <label class="field filter"><Icon name="search" size={16} /><input bind:value={filter} placeholder={say('player_filter')} aria-label={say('player_filter')} spellcheck="false" /></label>
  <div class="choices">
    {#each ['online', 'gone', 'banned'] as const as o (o)}<button aria-pressed={only === o} onclick={() => (only = o)}>{say(o)}<span class="num">{of(o).length}</span></button>{/each}
  </div>
</div>

<div class="list">
  <section class="plate table">
    <table>
      <thead><tr><th class="id">{say('col_id')}</th><th class="name">{say('col_name')}</th><th>{say(only === 'online' ? 'col_since' : 'col_seen')}</th>{#if only === 'online'}<th class="trip">{say('network')}</th>{/if}<th class="played">{say('col_played')}</th></tr></thead>
      <tbody>
        {#each rows as p, i (p.macca)}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <tr class:on={chosen?.macca === p.macca} tabindex="0" onclick={() => go('players', p.macca)} onkeydown={(e) => key(e, i)}>
            <td class="id num dim">{p.id ?? ''}</td>
            <td class="name">{p.name}{#if p.banned}<span class="dot bad"></span>{/if}</td>
            <td class="num">{only === 'online' ? since(p.since, time.now) : when(p.since)}</td>
            {#if only === 'online'}<td class="trip num" class:loud={(p.trip ?? 0) > 150}>{p.trip}&nbsp;ms</td>{/if}
            <td class="played num">{p.played < 30 && p.id !== undefined ? say('first_visit') : hours(p)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if !rows.length}<p class="dim empty">{say('nobody')}</p>{/if}
  </section>

  {#if chosen}
    <section class="plate one" aria-label={chosen.name}>
      <div>
        <div class="label">{chosen.id === undefined ? say('gone_since', when(chosen.since)) : say('player_n', chosen.id)}</div>
        <h2>{chosen.name}</h2>
        <button class="id-button code" onclick={copy} title={say('copy')}>macca:{chosen.macca.slice(0, 6)}…{chosen.macca.slice(-4)}<Icon name={copied ? 'check' : 'copy'} size={15} /></button>
      </div>
      {#if chosen.banned}
        <p class="ban"><b>{chosen.banned.until ? say('banned_until', when(chosen.banned.until)) : say('banned_for_good')}</b><br /><span class="soft">{chosen.banned.reason}</span></p>
      {/if}
      <div class="acts">
        {#if chosen.id !== undefined}
          <button class="button small" onclick={() => (doing = 'warn')}>{say('warn')}</button>
          <button class="button small" onclick={() => (doing = 'kick')}>{say('kick')}</button>
        {/if}
        <button class="button small" onclick={() => (doing = chosen!.banned ? 'unban' : 'ban')}>{say(chosen.banned ? 'unban' : 'ban')}</button>
      </div>
      <div>
        <div class="label">{say('what_happened')}</div>
        {#each past ?? [] as h (h.at + h.what)}
          <div class="line"><Icon name={icons[h.what]} size={16} /><span><b>{h.what === 'first' ? say('first') : say(`was_${h.what}` as Key, h.by)}</b>{#if h.reason}<small>{h.reason}</small>{/if}</span><time class="dim note">{when(h.at)}</time></div>
        {/each}
      </div>
    </section>
  {/if}
</div>
{#if doing && chosen}<Sanction what={doing} player={chosen} done={() => (doing = null)} />{/if}

<style>
  .head { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; min-height: 48px; }
  .filter { width: 240px; margin-left: auto; }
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
  @media (max-width: 1280px) { .list { grid-template-columns: minmax(0, 1fr); } .one { grid-row: 1; position: static; max-height: none; } }
  @media (max-width: 760px) { .filter { width: 100%; margin: 0; } .trip, .id { display: none; } .name { width: 44%; } }
</style>
