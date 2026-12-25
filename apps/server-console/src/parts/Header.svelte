<!-- Le haut de la page : chercher une ressource ou lancer une commande, d'où qu'on soit. « / » y mène. -->
<script lang="ts">
  import logo from '../assets/logo.png';
  import Icon from './Icon.svelte';
  import type { IconName } from '../lib/icons';
  import { can, commands, server, whose } from '../lib/link.svelte';
  import { order } from '../lib/order.svelte';
  import { language, say } from '../lib/texts';
  import { go, PAGES } from '../lib/view.svelte';

  let text = $state('');
  let open = $state(false);
  let at = $state(0);
  let input: HTMLInputElement;

  type Found = { icon: IconName; name: string; what: string; act: () => void };
  const found = $derived.by<Found[]>(() => {
    const words = text.trim().toLowerCase();
    if (!words) return [];
    const [first] = words.split(/\s+/);
    const all: Found[] = [];
    if (server.status.state === 'running' && commands().includes(first)) all.push({ icon: 'console', name: text.trim(), what: say('find_run'), act: () => { order(text); go('console'); } });
    for (const p of PAGES) if ((p !== 'players' || can('online')) && say(p).toLowerCase().startsWith(words)) all.push({ icon: p === 'home' ? 'home' : p, name: say(p), what: say('find_open'), act: () => go(p) });
    const close = server.resources.filter((r) => r.name.includes(words)).sort((a, b) => a.name.indexOf(words) - b.name.indexOf(words) || a.name.localeCompare(b.name));
    for (const p of can('online') ? server.online : []) if (p.name.toLowerCase().includes(words) || String(p.id) === words) all.push({ icon: 'user', name: p.name, what: say('player_n', p.id ?? ''), act: () => go('players', whose(p)) });
    for (const r of close) all.push({ icon: 'resources', name: r.name, what: say('name'), act: () => go('resources', r.name) });
    return all.slice(0, 8);
  });
  $effect(() => {
    text;
    at = 0;
  });

  function choose(f?: Found) {
    if (!f) return;
    f.act();
    text = '';
    open = false;
    input.blur();
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      at = (at + (e.key === 'ArrowDown' ? 1 : -1) + found.length) % Math.max(1, found.length);
    } else if (e.key === 'Enter') choose(found[at]);
    else if (e.key === 'Escape') {
      text = '';
      input.blur();
    }
  }
  function slash(e: KeyboardEvent) {
    const on = document.activeElement;
    if (e.key !== '/' || on instanceof HTMLInputElement || document.querySelector('dialog[open]')) return;
    e.preventDefault();
    input.focus();
  }
</script>

<svelte:window onkeydown={slash} />

<header>
  <a class="brand" href="#home"><img src={logo} alt="" width="32" height="32" /><span>MACCA</span></a>
  <div class="find">
    <label class="field">
      <Icon name="search" />
      <input bind:this={input} bind:value={text} onfocus={() => (open = true)} onblur={() => (open = false)} onkeydown={key} placeholder={say(can('online') ? 'find_all' : 'find')} aria-label={say(can('online') ? 'find_all' : 'find')}
        role="combobox" aria-expanded={open && !!text.trim()} aria-controls="found" aria-activedescendant={found[at] && `found-${at}`} autocomplete="off" spellcheck="false" />
      <kbd>/</kbd>
    </label>
    {#if open && text.trim()}
      <ul id="found" role="listbox">
        {#each found as f, i (i)}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <li id="found-{i}" role="option" aria-selected={i === at} onpointerdown={(e) => { e.preventDefault(); choose(f); }} onpointermove={() => (at = i)}>
            <Icon name={f.icon} /><b>{f.name}</b><span class="dim note">{f.what}</span>
          </li>
        {:else}
          <li class="dim none">{say('find_nothing')}</li>
        {/each}
      </ul>
    {/if}
  </div>
  {#if import.meta.env.MODE === 'demo'}<span class="example dim note">{language === 'fr' ? 'Serveur d’exemple : tout se clique, rien n’est vrai' : 'Example server: everything works, nothing is real'}</span>{/if}
</header>

<style>
  header { display: flex; align-items: center; gap: 24px; grid-column: 1 / -1; }
  .brand { display: flex; align-items: center; gap: 12px; width: 232px; color: var(--ink); font: 800 25px/1 var(--font-title); }
  .brand:hover { text-decoration: none; }
  .find { position: relative; flex: 1; max-width: 720px; }
  .field { background: var(--raised); }
  kbd { padding: 3px 8px; border-radius: 6px; background: var(--plate); border: 1px solid var(--raised-edge); font: 600 14px/1 var(--font-label); }
  ul { position: absolute; z-index: 4; inset: calc(100% + 6px) 0 auto; margin: 0; padding: 6px; list-style: none; border-radius: var(--radius-plate); background: var(--window); border: 1px solid var(--plate-edge); box-shadow: 0 16px 40px var(--shadow); }
  li { display: flex; align-items: center; gap: 12px; height: 44px; padding: 0 12px; border-radius: var(--radius-small); cursor: pointer; }
  li b { font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  li .note { margin-left: auto; white-space: nowrap; }
  li[aria-selected='true'] { background: var(--raised); }
  .none { cursor: default; }
  .example { margin-left: auto; }
  @media (max-width: 1280px) { .example { display: none; } }
  @media (max-width: 1000px) { .brand { width: 40px; } .brand span { display: none; } }
  @media (max-width: 760px) { header { gap: 12px; } kbd { display: none; } }
</style>
