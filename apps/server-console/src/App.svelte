<script lang="ts">
  import Confirm from './parts/Confirm.svelte';
  import Header from './parts/Header.svelte';
  import Icon from './parts/Icon.svelte';
  import Nav from './parts/Nav.svelte';
  import Console from './pages/Console.svelte';
  import Entry from './pages/Entry.svelte';
  import Home from './pages/Home.svelte';
  import Journal from './pages/Journal.svelte';
  import Players from './pages/Players.svelte';
  import Resources from './pages/Resources.svelte';
  import { afar, can, server } from './lib/link.svelte';
  import { language, say } from './lib/texts';
  import { time, view } from './lib/view.svelte';

  const pages = { home: Home, console: Console, players: Players, resources: Resources, journal: Journal };
  const Page = $derived(view.page === 'players' && !can('players') ? Home : pages[view.page]);
  const told = $derived(server.lost ? say(afar ? 'lost_afar' : 'lost') : time.now - server.refused.at < 5_000 ? say(server.refused.right ? 'no_right' : 'refused') : '');
  document.documentElement.lang = language;
  $effect(() => {
    document.title = server.status.name ? `${say(view.page)} · ${server.status.name}` : 'Macca';
  });
</script>

{#if server.out}
  <Entry />
{:else if !server.ready}
  <p class="wait soft" role="status">{say(server.lost ? 'lost' : 'connecting')}</p>
{:else}
  <div class="app">
    <Header />
    <Nav />
    <main>
      <p class="told" class:shown={told} role="status">{#if told}<Icon name="alert" />{told}{/if}</p>
      <Page />
    </main>
  </div>
  <Confirm />
{/if}

<style>
  /* D'ordinaire tout arrive avant qu'on le lise. */
  .wait { display: grid; place-content: center; min-height: 100vh; margin: 0; padding: 0 24px; text-align: center; animation: wait .2s .6s both; }
  @keyframes wait { from { opacity: 0; } }
  .app { display: grid; grid-template-columns: 232px minmax(0, 1fr); align-items: start; gap: 20px 24px; max-width: 1720px; margin: 0 auto; padding: 24px clamp(16px, 3vw, 48px) 48px; }
  main { display: grid; gap: 16px; }
  /* Par-dessus, jamais dans la page : rien ne descend quand le serveur s'éloigne une seconde. */
  .told { position: fixed; z-index: 5; left: 50%; bottom: 24px; transform: translateX(-50%); display: none; align-items: center; gap: 12px; padding: 14px 20px; border-radius: var(--radius-control); background: var(--window); border: 1px solid var(--plate-edge); box-shadow: 0 16px 40px var(--shadow); }
  .told.shown { display: flex; }
  @media (max-width: 1000px) { .app { grid-template-columns: 64px minmax(0, 1fr); } }
  @media (max-width: 760px) { .app { grid-template-columns: minmax(0, 1fr); padding: 16px 14px 96px; } }
</style>
