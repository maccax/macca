<!-- Un mot à tous les joueurs, tel qu'ils le verront. -->
<script lang="ts">
  import { ask, latest } from '../lib/link.svelte';
  import { say } from '../lib/texts';

  let { done }: { done: () => void } = $props();
  let dialog: HTMLDialogElement;
  let text = $state('');
  $effect(() => dialog.showModal());
  function send() {
    void ask({ do: 'announce', text: text.trim() });
    dialog.close();
  }
</script>

<dialog bind:this={dialog} onclose={done} aria-labelledby="announce-title">
  <form method="dialog" onsubmit={(e) => { e.preventDefault(); send(); }}>
    <h2 id="announce-title">{say('announce_title')}</h2>
    <textarea bind:value={text} rows="3" maxlength="200" placeholder={say('announce_hint')} aria-label={say('announce_title')}></textarea>
    <p class="dim note">{say('announce_note', latest()?.players ?? 0)}</p>
    <div class="end"><button type="button" class="button" onclick={() => dialog.close()}>{say('cancel')}</button><button class="button main" disabled={!text.trim()}>{say('announce')}</button></div>
  </form>
</dialog>

<style>
  dialog { width: min(520px, calc(100vw - 32px)); padding: 26px 28px; border: 1px solid var(--plate-edge); border-radius: var(--radius-window); background: var(--window); color: var(--ink); box-shadow: 0 24px 60px var(--shadow); }
  dialog::backdrop { background: var(--scrim); }
  form { display: grid; gap: 14px; }
  textarea { width: 100%; padding: 12px 14px; border: 1px solid var(--raised-edge); border-radius: var(--radius-control); background: var(--sunken); color: var(--ink); font: 400 var(--size-text) / 1.5 var(--font-text); resize: vertical; }
  textarea::placeholder { color: var(--dim); opacity: 1; }
  .end { display: flex; justify-content: flex-end; gap: 10px; margin-top: 4px; }
</style>
