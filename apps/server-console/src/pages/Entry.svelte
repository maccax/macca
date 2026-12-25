<!-- Pas entré : ce qu'il faut faire, depuis la machine du serveur. -->
<script lang="ts">
  import logo from '../assets/logo.png';
  import Icon from '../parts/Icon.svelte';
  import { afar, server } from '../lib/link.svelte';
  import { say } from '../lib/texts';
</script>

<main>
  <div class="brand"><img src={logo} alt="" width="38" height="38" /><span>MACCA</span></div>
  {#if afar}
  <section class="plate">
    <h2>{say(server.denied ? 'denied' : 'entry_afar')}</h2>
    <p class="soft">{say(server.denied ? 'denied_note' : 'entry_afar_note')}</p>
  </section>
  {:else}
  <section class="plate">
    <h2>{say('entry')}</h2>
    <p class="soft">{say('entry_note')}</p>
    <ul>
      <li><Icon name="home" /><span><b>{say('entry_windows')}</b><br />{say('entry_windows_note')}</span></li>
      <li><Icon name="console" /><span><b>{say('entry_linux')}</b><br />{say('entry_linux_note')}<code>macca-server --console</code></span></li>
    </ul>
  </section>
  <p class="dim note">{say('entry_closed')}</p>
  {/if}
</main>

<style>
  main { display: grid; gap: 22px; width: min(560px, calc(100vw - 32px)); margin: 0 auto; min-height: 100vh; align-content: center; }
  .brand { display: flex; align-items: center; justify-content: center; gap: 12px; font: 800 30px/1 var(--font-title); }
  .plate { display: grid; gap: 14px; padding: 30px 32px; border-radius: var(--radius-window); }
  ul { display: grid; gap: 18px; margin: 6px 0 0; padding: 20px 0 0; list-style: none; border-top: 1px solid var(--line); }
  li { display: flex; gap: 14px; color: var(--soft); }
  li :global(svg) { margin-top: 3px; color: var(--dim); }
  li b { font-weight: 500; color: var(--ink); }
  code { display: block; margin-top: 10px; padding: 10px 14px; border-radius: var(--radius-small); background: var(--sunken); border: 1px solid var(--raised-edge); font: 14px var(--font-code); color: var(--ink); user-select: all; }
  main > .note { text-align: center; }
</style>
