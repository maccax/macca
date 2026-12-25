import { mount } from 'svelte';
import './macca.css';
import './style.css';
import App from './App.svelte';
import { start } from './lib/link.svelte';

// Les polices d'abord, une seconde au plus : arrivées après, elles déplaceraient toute la page sous les yeux.
const fonts = Promise.allSettled([...document.fonts].map((f) => f.load()));
const late = new Promise((done) => setTimeout(done, 1000));

void Promise.all([start(), Promise.race([fonts, late])]).then(() => mount(App, { target: document.getElementById('app')! }));
