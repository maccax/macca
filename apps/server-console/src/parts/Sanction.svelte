<!-- Prévenir, expulser, bannir : la raison d'abord, puisque le joueur la lira et que l'équipe la retrouvera. -->
<script lang="ts">
  import { ask, whose } from '../lib/link.svelte';
  import { say, type Key } from '../lib/texts';
  import type { Player } from '../lib/types';

  let { what, player, done }: { what: 'warn' | 'kick' | 'ban' | 'unban'; player: Player; done: () => void } = $props();
  let dialog: HTMLDialogElement;
  let reason = $state('');
  let hours = $state(24);
  $effect(() => dialog.showModal());

  const LENGTHS: [number, Key][] = [[2, 'two_hours'], [24, 'one_day'], [168, 'one_week'], [0, 'for_good']];
  function send() {
    void ask({ do: what, who: whose(player), name: player.name, reason: reason.trim(), ...(what === 'ban' && hours ? { hours } : {}) });
    dialog.close();
  }
</script>

<dialog bind:this={dialog} onclose={done} aria-labelledby="sanction-title">
  <form method="dialog" onsubmit={(e) => { e.preventDefault(); send(); }}>
    <h2 id="sanction-title">{say(`${what}_title` as Key, player.name || whose(player))}</h2>
    {#if what === 'ban'}
      <div class="choices" role="group" aria-label={say('how_long')}>{#each LENGTHS as [h, k] (h)}<button type="button" aria-pressed={hours === h} onclick={() => (hours = h)}>{say(k)}</button>{/each}</div>
    {/if}
    {#if what !== 'unban'}
      <label><span class="soft">{say('reason')}</span><textarea bind:value={reason} rows="3" maxlength="200" placeholder={say(`${what}_hint` as Key)}></textarea></label>
    {/if}
    {#if what === 'warn'}<p class="dim note">{say('warn_note')}</p>{/if}
    <div class="end">
      <button type="button" class="button" onclick={() => dialog.close()}>{say('cancel')}</button>
      <button class="button main" disabled={what !== 'unban' && !reason.trim()}>{say(what)}</button>
    </div>
  </form>
</dialog>

<style>
  dialog { width: min(520px, calc(100vw - 32px)); padding: 26px 28px; border: 1px solid var(--plate-edge); border-radius: var(--radius-window); background: var(--window); color: var(--ink); box-shadow: 0 24px 60px var(--shadow); }
  dialog::backdrop { background: var(--scrim); }
  form, label { display: grid; gap: 14px; }
  label { gap: 8px; }
  h2 { overflow-wrap: anywhere; }
  .choices { justify-self: start; }
  textarea { width: 100%; padding: 12px 14px; border: 1px solid var(--raised-edge); border-radius: var(--radius-control); background: var(--sunken); color: var(--ink); font: 400 var(--size-text) / 1.5 var(--font-text); resize: vertical; }
  textarea::placeholder { color: var(--dim); opacity: 1; }
  .end { display: flex; justify-content: flex-end; gap: 10px; margin-top: 4px; }
</style>
