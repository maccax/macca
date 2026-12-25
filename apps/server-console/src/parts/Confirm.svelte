<script lang="ts">
  import { latest } from '../lib/link.svelte';
  import { confirm, forget, pending } from '../lib/order.svelte';
  import { say } from '../lib/texts';

  let dialog: HTMLDialogElement;
  const open = $derived(!!(pending.line || pending.server));
  const players = $derived(latest()?.players ?? 0);
  $effect(() => (open ? dialog.showModal() : dialog.close()));
  const title = $derived(pending.server === 'stop' ? say('confirm_stop') : pending.server ? say('confirm_restart') : say('confirm_command'));
</script>

<dialog bind:this={dialog} onclose={forget} aria-labelledby="confirm-title">
  <form method="dialog" onsubmit={confirm}>
    <h2 id="confirm-title">{title}</h2>
    {#if pending.server}
      <p class="soft">{players ? say('sent_away', players) : say('nobody_in')}{' '}{#if pending.server === 'stop'}{say('confirm_stop_note')}{:else if players}{say('confirm_restart_note')}{/if}</p>
    {:else}
      <p class="soft">{say('confirm_command_note')} <span class="code">{pending.line}</span></p>
    {/if}
    <div class="end">
      <button type="button" class="button" onclick={forget}>{say('cancel')}</button>
      <button class="button main">{pending.server ? say(pending.server) : say('run')}</button>
    </div>
  </form>
</dialog>

<style>
  dialog { width: min(480px, calc(100vw - 32px)); padding: 26px 28px; border: 1px solid var(--plate-edge); border-radius: var(--radius-window); background: var(--window); color: var(--ink); box-shadow: 0 24px 60px var(--shadow); }
  dialog::backdrop { background: var(--scrim); }
  form { display: grid; gap: 14px; }
  .end { display: flex; justify-content: flex-end; gap: 10px; margin-top: 8px; }
  .code { color: var(--ink); overflow-wrap: anywhere; }
</style>
