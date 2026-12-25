<!-- Une ressource : ce qu'on lui reproche, ses boutons, puis ce qu'une mesure de dix secondes y a trouvé, et quoi essayer. -->
<script lang="ts">
  import Icon from './Icon.svelte';
  import Meter from './Meter.svelte';
  import { advice } from '../lib/advice';
  import { bytes, clock, millis, rate } from '../lib/format';
  import { reasons } from '../lib/heavy';
  import { ask, latest, may, server } from '../lib/link.svelte';
  import { order } from '../lib/order.svelte';
  import { say } from '../lib/texts';
  import type { Resource } from '../lib/types';
  import { time } from '../lib/view.svelte';

  let { r }: { r: Resource } = $props();
  const on = $derived(server.status.state === 'running');
  /** Dans une commande, les guillemets gardent les blancs d'un nom. */
  const name = $derived(/\s/.test(r.name) ? `"${r.name}"` : r.name);
  const why = $derived(server.whys[r.name]);
  const left = $derived(server.measuring?.resource === r.name ? Math.max(1, Math.ceil((server.measuring.until - time.now) / 1000)) : 0);
  const found = $derived(reasons(r, latest()));
  const most = $derived(Math.max(1, ...(why?.sends.map((s) => s.bytes) ?? [])));
  const tips = $derived(why ? advice(why, latest()?.players ?? 0) : []);
</script>

<section class="plate why" aria-label={r.name}>
  <div>
    <h2>{r.name}</h2>
    <p class="soft state">{#if r.state === 'started'}{found.length ? found.join(', ') : say('nothing_to_look')}{:else}{say(r.state === 'failed' ? 'state_failed' : 'state_stopped')}{/if}</p>
  </div>
  {#if on}<div class="acts">
    {#if r.state === 'started'}
      {#if may('restart')}<button class="button small" onclick={() => ask({ do: 'command', line: `restart ${name}` })}><Icon name="restart" size={16} />{say('restart')}</button>{/if}
      {#if may('stop')}<button class="button small" onclick={() => order(`stop ${name}`)}><Icon name="stop" size={16} />{say('stop')}</button>{/if}
    {:else if may('start')}
      <button class="button small" onclick={() => ask({ do: 'command', line: `start ${name}` })}><Icon name="play" size={16} />{say('start')}</button>
    {/if}
  </div>{/if}

  {#if r.state === 'started' && may('why')}
    <button class="button main go" disabled={!on || !!server.measuring} onclick={() => ask({ do: 'why', resource: r.name })}>
      <Icon name={left ? 'timer' : 'search'} />{left ? say('why_wait', left) : say(why ? 'why_again' : 'why')}
    </button>
    <p class="dim note">{why ? say('why_at', clock(why.at), why.seconds) : say('why_intro')}</p>
  {/if}

  {#if why && r.state === 'started'}
    <div>
      <div class="label">{say('takes_time')}</div>
      {#each why.time as t (t.where + t.kind)}
        <div class="line">
          <span class="code">{t.where}</span><span class="num">{Math.round(t.share * 100)} %</span>
          <span class="dim note">{say(t.kind)}, {say('times_each', rate(t.rate), millis(t.each))}</span>
          <Meter share={t.share} loud={t.share > 0.5 && found.length > 0} />
        </div>
      {:else}<p class="dim note none">{say('takes_nothing')}</p>{/each}
    </div>
    <div>
      <div class="label">{say('takes_network')}</div>
      {#each why.sends as s (s.name + s.kind)}
        <div class="line">
          <span class="code">{s.name}</span><span class="num">{say('per_second', bytes(s.bytes))}</span>
          <span class="dim note">{say(s.kind)}, {s.players < 0.5 ? say('times_nobody', rate(s.rate)) : s.players < 1.5 ? say('times_player', rate(s.rate)) : say('times_players', rate(s.rate), Math.round(s.players))}</span>
          <Meter share={s.bytes / most} />
        </div>
      {:else}<p class="dim note none">{say('sends_nothing')}</p>{/each}
    </div>
    <div>
      <div class="label"><Icon name="lightbulb" size={16} />{say('to_try')}</div>
      {#each tips as t (t)}<p class="tip soft">{t}</p>{:else}<p class="tip soft">{say('try_nothing')}</p>{/each}
    </div>
  {/if}
</section>

<style>
  .why { display: grid; gap: 18px; align-content: start; position: sticky; top: 24px; max-height: calc(100vh - 48px); overflow: auto; }
  h2 { overflow-wrap: anywhere; }
  .state { margin-top: 8px; }
  .acts { display: flex; gap: 8px; }
  .go { width: 100%; font-variant-numeric: tabular-nums; }
  .go + .note { margin-top: -8px; }
  .label { display: flex; align-items: center; gap: 8px; margin-bottom: 4px; }
  .line { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 2px 12px; padding: 11px 0; border-top: 1px solid var(--line); }
  .label + .line { border-top: 0; }
  .line .code { overflow-wrap: anywhere; }
  .line .note, .line :global(.track) { grid-column: 1 / -1; }
  .line :global(.track) { margin-top: 5px; }
  .none, .tip { padding: 8px 0; }
  @media (max-width: 1280px) { .go { max-width: 360px; } }
  .tip + .tip { border-top: 1px solid var(--line); }
</style>
