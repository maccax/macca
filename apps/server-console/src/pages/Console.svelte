<!-- La console du serveur, et une commande. Elle suit la suite, sauf quand on remonte lire. -->
<script lang="ts">
  import { tick } from 'svelte';
  import Icon from '../parts/Icon.svelte';
  import Lines from '../parts/Lines.svelte';
  import { commands, server } from '../lib/link.svelte';
  import { order } from '../lib/order.svelte';
  import { say } from '../lib/texts';

  let box: HTMLDivElement;
  let follow = $state(true);
  let errors = $state(false);
  let filter = $state('');
  let line = $state('');
  let past = $state<string[]>([]);
  let back = 0;
  /** Une commande n'a de sens que si quelqu'un l'écoute. */
  const off = $derived(server.status.state !== 'running' ? 'type_off' : commands().length ? undefined : 'type_none');

  const words = $derived(filter.trim().toLowerCase());
  const shown = $derived(server.lines.filter((l) => (!errors || l.level === 'error') && (!words || l.text.toLowerCase().includes(words) || l.from.toLowerCase().includes(words))));
  // Ce qui commence comme ce qu'on tape : une commande, puis le nom d'une ressource.
  const next = $derived.by(() => {
    const parts = line.trimStart().split(' ');
    const last = parts[parts.length - 1].toLowerCase();
    if (!last) return '';
    const from = parts.length === 1 ? commands() : server.resources.map((r) => r.name);
    return from.find((n) => n.startsWith(last) && n !== last)?.slice(last.length) ?? '';
  });

  $effect(() => {
    shown.length;
    if (follow) void tick().then(() => box?.scrollTo({ top: box.scrollHeight }));
  });
  const scrolled = () => (follow = box.scrollHeight - box.scrollTop - box.clientHeight < 24);
  function send(e: SubmitEvent) {
    e.preventDefault();
    if (!line.trim()) return;
    past = [...past.filter((p) => p !== line), line].slice(-50);
    back = 0;
    order(line);
    line = '';
    follow = true;
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'Tab' && next && !e.shiftKey) {
      e.preventDefault();
      line += next + ' ';
    } else if (e.key === 'ArrowUp' || e.key === 'ArrowDown') {
      e.preventDefault();
      back = Math.min(past.length, Math.max(0, back + (e.key === 'ArrowUp' ? 1 : -1)));
      line = back ? past[past.length - back] : '';
    }
  }
</script>

<div class="head">
  <h1>{say('console')}</h1>
  <label class="field filter"><Icon name="search" size={16} /><input bind:value={filter} placeholder={say('filter')} aria-label={say('filter')} spellcheck="false" /></label>
  <div class="choices">
    <button aria-pressed={!errors} onclick={() => (errors = false)}>{say('everything')}</button>
    <button aria-pressed={errors} onclick={() => (errors = true)}>{say('errors_only')}</button>
  </div>
</div>

<section class="plate">
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="lines" bind:this={box} onscroll={scrolled} tabindex="0" role="log" aria-label={say('console')}>
    {#if shown.length}<Lines lines={shown} />{:else}<p class="dim">{say(words ? 'find_nothing' : 'console_empty')}</p>{/if}
  </div>
  <button class="button small follow" class:shown={!follow} onclick={() => { follow = true; box.scrollTo({ top: box.scrollHeight }); }}><Icon name="bottom" size={16} />{say('to_bottom')}</button>
  <form onsubmit={send}>
    <label class="field type"><Icon name="right" size={16} />
      <span class="typed"><input bind:value={line} onkeydown={key} disabled={!!off} placeholder={say(off ?? 'type_here')} aria-label={say('type_here')} autocomplete="off" spellcheck="false" />{#if next}<span class="ghost" aria-hidden="true"><i>{line}</i>{next}</span>{/if}</span>
      {#if next}<kbd>Tab</kbd>{/if}
    </label>
  </form>
</section>

<style>
  .head { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; min-height: 48px; }
  .filter { width: 260px; margin-left: auto; height: 44px; }
  .plate { position: relative; display: grid; grid-template-rows: minmax(0, 1fr) auto; gap: 14px; height: calc(100vh - 188px); min-height: 360px; padding: 18px 20px 20px; }
  .lines { overflow: auto; overscroll-behavior: contain; border-radius: var(--radius-small); }
  .follow { position: absolute; right: 28px; bottom: 78px; display: none; }
  .follow.shown { display: inline-flex; }
  .type { font: 14px var(--font-code); }
  .typed { position: relative; flex: 1; height: 100%; }
  .ghost { position: absolute; inset: 0; display: flex; align-items: center; white-space: pre; pointer-events: none; color: var(--dim); }
  .ghost i { visibility: hidden; font-style: normal; }
  kbd { padding: 3px 8px; border-radius: 6px; background: var(--raised); border: 1px solid var(--raised-edge); font: 600 14px/1 var(--font-label); }
  @media (max-width: 760px) { .filter { width: 100%; margin: 0; } .plate { height: calc(100vh - 330px); } }
</style>
