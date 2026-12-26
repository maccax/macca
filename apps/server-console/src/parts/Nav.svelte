<script lang="ts">
  import Icon from './Icon.svelte';
  import type { IconName } from '../lib/icons';
  import { alive, can, latest, players, server } from '../lib/link.svelte';
  import { reasons } from '../lib/heavy';
  import { say } from '../lib/texts';
  import { link, PAGES, theme, turn, view, type Page } from '../lib/view.svelte';

  const icons: Record<Page, IconName> = { home: 'home', console: 'console', players: 'players', resources: 'resources', journal: 'journal' };
  const shown = $derived(PAGES.filter((p) => p !== 'players' || can('online')));
  const looks = $derived(alive() ? server.resources.filter((r) => reasons(r, latest()).length).length : 0);
</script>

<nav class="plate" aria-label="Macca">
  {#each shown as p (p)}
    <a href={link(p)} title={say(p)} aria-label={say(p)} aria-current={view.page === p ? 'page' : undefined}>
      <Icon name={icons[p]} /><span class="name">{say(p)}</span>
      {#if p === 'players'}<span class="count num">{players()}</span>{/if}
      {#if p === 'resources' && looks}<span class="count num"><span class="dot look"></span>{looks}</span>{/if}
    </a>
  {/each}
  <div class="who">
    <span class="you"><b>{server.me?.name ?? 'Macca'}</b><span class="dim note">{say(server.me ? 'with_macca' : 'here')}</span></span>
    <button class="turn" onclick={turn} title={say(theme.dark ? 'light' : 'dark')} aria-label={say(theme.dark ? 'light' : 'dark')}><Icon name={theme.dark ? 'sun' : 'moon'} /></button>
  </div>
</nav>

<style>
  nav { display: flex; flex-direction: column; gap: 4px; padding: 8px; position: sticky; top: 24px; height: calc(100vh - 124px); min-height: 320px; }
  a { display: flex; align-items: center; gap: 12px; height: 44px; padding: 0 14px; border-radius: var(--radius-small); color: var(--soft); font-weight: 500; }
  a:hover { background: var(--raised); text-decoration: none; }
  a[aria-current] { background: var(--picked); color: var(--on-picked); }
  .count { display: flex; align-items: center; gap: 7px; margin-left: auto; font-size: 14px; }
  .who { display: flex; align-items: center; margin-top: auto; padding: 10px 6px 4px 14px; border-top: 1px solid var(--line); }
  .you { display: grid; line-height: 1.4; margin-right: auto; }
  .you b { font-weight: 500; }
  .turn { display: grid; place-items: center; width: 40px; height: 40px; border-radius: var(--radius-small); color: var(--soft); }
  .turn:hover { background: var(--raised); }
  @media (max-width: 1000px) {
    nav { width: 64px; }
    .name, .you, .count { display: none; }
    a { justify-content: center; padding: 0; }
    .who { padding: 8px 0 0; justify-content: center; }
  }
  @media (max-width: 760px) {
    nav { position: fixed; inset: auto 0 0; z-index: 3; flex-direction: row; width: auto; height: auto; min-height: 0; padding-bottom: max(8px, env(safe-area-inset-bottom)); border-width: 1px 0 0; border-radius: var(--radius-window) var(--radius-window) 0 0; }
    a { flex: 1; height: 48px; }
    .who { display: none; }
  }
</style>
