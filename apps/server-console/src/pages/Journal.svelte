<!-- Qui a fait quoi : les gestes des administrateurs, les plantages, les relances. -->
<script lang="ts">
  import Icon from '../parts/Icon.svelte';
  import type { IconName } from '../lib/icons';
  import { when } from '../lib/format';
  import { report, server } from '../lib/link.svelte';
  import { say, type Key } from '../lib/texts';
  import type { Deed } from '../lib/types';

  let dialog: HTMLDialogElement;
  let text = $state('');
  let name = $state('');
  async function read(file: string) {
    [name, text] = [file, ''];
    dialog.showModal();
    const found = await report(file).catch(() => say('report_gone'));
    // Un autre s'est peut-être ouvert entre-temps.
    if (name === file) text = found;
  }
  /** Arrivé tout seul : personne ne l'a fait. */
  const own = (d: Deed) => ['crash', 'stuck', 'frozen', 'settings', 'gave_up', 'planned'].includes(d.what);
  const icons: Record<Deed['what'], IconName> = { entry: 'user', command: 'console', restart: 'restart', stop: 'power', start: 'play', warn: 'info', kick: 'leave', ban: 'alert', unban: 'check', port: 'shield', crash: 'alert', stuck: 'alert', settings: 'alert', gave_up: 'alert', wrong_password: 'alert', schedule: 'clock', skip: 'clock', planned: 'clock', frozen: 'alert' };
</script>

<div class="head"><h1>{say('journal')}</h1><span class="soft">{say('journal_intro')}</span></div>
<section class="plate">
  <ul>
    {#each server.deeds as d (d.at + d.what + d.detail)}
      <li class:look={own(d) && d.what !== 'planned'}>
        <Icon name={icons[d.what]} />
        <span>{#if !own(d)}<b title={d.id}>{d.who || say('the_machine')}</b>{' '}{/if}<span class="soft">{say(`did_${d.what}` as Key)}</span>{#if d.detail}<span class="code">{d.detail}</span>{/if}</span>
        {#if d.report}<button class="read" onclick={() => read(d.report!)}>{say('read_report')}</button>{/if}
        <time class="dim num">{when(d.at)}</time>
      </li>
    {/each}
  </ul>
</section>
<dialog bind:this={dialog} aria-label={name}>
  <div class="top"><h2>{name.replace(/^crash-|\.txt$/g, '').replace('_', ' ')}</h2><button class="button small" onclick={() => dialog.close()}>{say('close')}</button></div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <pre tabindex="0">{text}</pre>
</dialog>

<style>
  .head { display: flex; align-items: baseline; flex-wrap: wrap; gap: 6px 14px; min-height: 48px; }
  .plate { padding: 6px 24px; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: grid; grid-template-columns: auto minmax(0, 1fr) auto 132px; align-items: center; gap: 14px; min-height: 52px; padding: 8px 0; border-top: 1px solid var(--line); color: var(--dim); }
  li:first-child { border-top: 0; }
  li > span { color: var(--ink); }
  li.look > :global(svg) { color: var(--accent); }
  b { font-weight: 500; }
  .read { color: var(--accent); font-weight: 500; }
  .read:hover { text-decoration: underline; text-underline-offset: 3px; }
  dialog { width: min(1100px, calc(100vw - 32px)); max-height: calc(100vh - 64px); padding: 22px 24px; border: 1px solid var(--plate-edge); border-radius: var(--radius-window); background: var(--window); color: var(--ink); box-shadow: 0 24px 60px var(--shadow); }
  dialog::backdrop { background: var(--scrim); }
  .top { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-bottom: 14px; }
  pre { margin: 0; padding: 16px; max-height: calc(100vh - 200px); overflow: auto; border-radius: var(--radius-control); background: var(--sunken); font: 14px/1.7 var(--font-code); color: var(--soft); white-space: pre-wrap; overflow-wrap: anywhere; }
  time { grid-column: 4; text-align: right; }
  .code { margin-left: 8px; overflow-wrap: anywhere; }
  @media (max-width: 760px) { li { grid-template-columns: auto minmax(0, 1fr); } time, li .read { grid-column: 2; text-align: left; } }
</style>
