<script lang="ts">
  import { fly } from 'svelte/transition';
  import type { Car } from '../messages';
  import { ask, listen } from './script';

  // `null`: the garage is closed, nothing is drawn.
  let cars = $state<Car[] | null>(null);
  let chosen = $state(0);

  listen((m) => {
    if (m.action === 'open') chosen = 0;
    cars = m.action === 'close' ? null : m.cars;
  });
  ask('ready', null).then((list) => (cars = list));

  const take = (car: Car) => ask('take', { model: car.model });

  function key(e: KeyboardEvent) {
    if (!cars) return;
    if (!cars.length && e.key !== 'Escape') return;
    if (e.key === 'ArrowDown') chosen = (chosen + 1) % cars.length;
    else if (e.key === 'ArrowUp') chosen = (chosen + cars.length - 1) % cars.length;
    else if (e.key === 'Enter') take(cars[chosen]);
    else if (e.key === 'Escape') ask('close', null);
  }
</script>

<svelte:window onkeydown={key} />

{#if cars}
  <section transition:fly={{ y: 12, duration: 200 }}>
    <h1>Garage</h1>
    <ul>
      {#each cars as car, i (car.model)}
        <li>
          <button class:chosen={i === chosen} onmouseenter={() => (chosen = i)} onclick={() => take(car)}>
            {car.name}
            <small>{car.taken ? `taken: ${car.taken}` : 'never taken'}</small>
          </button>
        </li>
      {/each}
    </ul>
    <p>Enter: take it out. Esc: close.</p>
  </section>
{/if}

<style>
  section {
    position: fixed;
    right: 3rem;
    bottom: 7.5rem;
    width: 21rem;
    padding: 1.25rem;
    border-radius: 0.6rem;
    background: rgb(var(--back) / 0.92);
  }

  h1 {
    margin: 0 0.25rem 0.75rem;
    font: italic 800 1.65rem var(--title);
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: rgb(var(--pink));
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    width: 100%;
    margin-bottom: 0.4rem;
    padding: 0.6rem 0.85rem;
    border: 0;
    border-radius: 0.4rem;
    background: rgb(var(--text) / 0.06);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  small {
    font: 0.8rem var(--mono);
    opacity: 0.8;
  }

  /* Any text on pink is black. */
  .chosen {
    background: rgb(var(--pink));
    color: #000;
  }

  p {
    margin: 0.85rem 0.25rem 0;
    font: 0.8rem var(--mono);
    opacity: 0.75;
  }
</style>
