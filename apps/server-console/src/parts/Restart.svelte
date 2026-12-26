<!-- Le prochain redémarrage prévu, le sauter, changer les heures. -->
<script lang="ts">
  import Icon from './Icon.svelte';
  import { clockAt, since } from '../lib/format';
  import { ask, mayQuit, server } from '../lib/link.svelte';
  import { say } from '../lib/texts';
  import { time } from '../lib/view.svelte';

  let dialog: HTMLDialogElement;
  let hours = $state<string[]>([]);
  let more = $state('06:00');
  /** Une heure tapée, pas encore ajoutée. */
  let typed = false;
  const next = $derived(server.schedule.next);
  function open() {
    hours = [...server.schedule.hours];
    typed = false;
    dialog.showModal();
  }
  function add() {
    if (more) hours = [...new Set([...hours, more])].sort();
    typed = false;
  }
  function enter(e: KeyboardEvent) {
    if (e.key !== 'Enter') return;
    e.preventDefault();
    add();
  }
  function send() {
    if (typed) add();
    void ask({ do: 'schedule', hours });
    dialog.close();
  }
</script>

<section class="plate">
  <div class="label">{say('next_restart')}</div>
  <p class="big"><b>{next ? clockAt(next, server.schedule.offset) : say('no_restart')}</b>{#if next}<span class="dim">{say('in_time', since(time.now, next))}</span>{/if}</p>
  <p class="soft note">{say(next ? 'restart_note' : 'no_restart_note')}</p>
  {#if mayQuit()}<div class="acts">
    {#if next}<button onclick={() => ask({ do: 'skip', next })}>{say('skip')}</button>{/if}
    <button onclick={open}>{say('change_hours')}</button>
  </div>{/if}
</section>

<dialog bind:this={dialog} aria-labelledby="hours-title">
  <form method="dialog" onsubmit={(e) => { e.preventDefault(); send(); }}>
    <h2 id="hours-title">{say('hours_title')}</h2>
    <div class="hours">
      {#each hours as h (h)}<span class="hour num">{h}<button type="button" onclick={() => (hours = hours.filter((x) => x !== h))} aria-label={say('remove_hour', h)}><Icon name="close" size={15} /></button></span>{:else}<span class="dim">{say('no_restart')}</span>{/each}
    </div>
    <div class="add"><input type="time" bind:value={more} oninput={() => (typed = true)} onkeydown={enter} aria-label={say('add_hour')} /><button type="button" class="button" onclick={add} disabled={!more}>{say('add_hour')}</button></div>
    {#if server.schedule.offset !== undefined && server.schedule.offset !== -new Date(time.now).getTimezoneOffset()}<p class="dim note">{say('hours_there', clockAt(time.now, server.schedule.offset))}</p>{/if}
    <div class="end"><button type="button" class="button" onclick={() => dialog.close()}>{say('cancel')}</button><button class="button main">{say('save')}</button></div>
  </form>
</dialog>

<style>
  .big { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 12px; margin: 14px 0 8px; }
  .big b { font: 700 var(--size-section) / 1 var(--font-title); }
  .acts { display: flex; gap: 22px; margin-top: 14px; }
  .acts button { color: var(--accent); font-weight: 500; }
  .acts button:hover { text-decoration: underline; text-underline-offset: 3px; }
  dialog { width: min(480px, calc(100vw - 32px)); padding: 26px 28px; border: 1px solid var(--plate-edge); border-radius: var(--radius-window); background: var(--window); color: var(--ink); box-shadow: 0 24px 60px var(--shadow); }
  dialog::backdrop { background: var(--scrim); }
  form { display: grid; gap: 16px; }
  .hours { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; min-height: 42px; }
  .hour { display: inline-flex; align-items: center; gap: 4px; height: 42px; padding: 0 4px 0 14px; border-radius: var(--radius-control); background: var(--raised); border: 1px solid var(--raised-edge); font-size: 16px; }
  .hour button { display: grid; place-items: center; width: 32px; height: 32px; color: var(--dim); }
  .hour button:hover { color: var(--ink); }
  .add { display: flex; gap: 10px; }
  input { height: 44px; padding: 0 14px; border: 1px solid var(--raised-edge); border-radius: var(--radius-control); background: var(--sunken); font: 600 16px var(--font-label); }
  .end { display: flex; justify-content: flex-end; gap: 10px; }
</style>
