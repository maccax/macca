// Un serveur d'exemple, pour dessiner la page sans serveur : `npm run demo`. Absent de la page livrée.
import type { Ask, Wire } from './lib/link.svelte';
import { alive, told, whose } from './lib/link.svelte';
import type { Deed, Found, Line, Numbers, Past, Player, Resource, Status, Why } from './lib/types';
import { theme, turn } from './lib/view.svelte';

// Toujours les mêmes « hasards » : deux images prises à deux moments se comparent.
let seed = 7;
const random = () => ((seed = (seed * 16807) % 2147483647) - 1) / 2147483646;
const around = (n: number, part = 0.08) => n * (1 + (random() - 0.5) * 2 * part);

const KB = 1024;
const MB = 1024 * KB;
const fixed = new URLSearchParams(location.search).has('fixe');
const NOW = fixed ? new Date(2026, 11, 24, 21, 6, 2).getTime() : Date.now();
const shift = Date.now() - NOW;
if (fixed) {
  const real = Date.now;
  Date.now = () => real() - shift;
}
const ago = (minutes: number, seconds = 0) => NOW - minutes * 60_000 - seconds * 1000;

type Row = [string, number, number, number, number, number?];
// Nom, moyenne et plus long (µs), mémoire (Mo), envoyé (Ko/s), erreurs.
const ROWS: Row[] = [
  ['garage', 5120, 11020, 18.2, 833, 3], ['housing', 210, 12410, 22.4, 12], ['inventory', 612, 2380, 24.1, 96], ['phone', 384, 1910, 31.6, 41], ['jobs', 192, 1240, 9.8, 22], ['police', 164, 980, 12.3, 31],
  ['vehicles', 151, 1420, 8.7, 37], ['ambulance', 96, 610, 6.1, 14], ['fuel', 88, 340, 2.2, 9], ['bank', 74, 520, 5.4, 4], ['hud', 66, 210, 1.9, 118], ['clothing', 61, 730, 14.8, 6], ['weather', 22, 90, 0.9, 3],
  ['chat', 18, 160, 1.4, 5], ['fishing', 34, 260, 3.1, 7], ['taxi', 27, 190, 2.7, 4], ['mechanic', 41, 380, 4.4, 8], ['casino', 52, 470, 7.9, 11], ['doors', 48, 120, 2.0, 2], ['radio', 12, 70, 0.8, 1],
];
const REST = 'admin-menu airport barber boats bowling burger-shot cinema court docks drinks elevators events farming fireworks gangs gym heists hunting identity insurance keys licenses lottery map-edits market metro music news parking pawnshop petrol pets post spawn tattoos trucking'.split(' ');
REST.forEach((name) => ROWS.push([name, Math.round(4 + random() * 24), Math.round(40 + random() * 300), +(0.4 + random() * 3).toFixed(1), +(random() * 1.4).toFixed(1)]));

/** `?neuf` : un serveur installé il y a une minute, sans joueur ni courbe. */
const fresh = new URLSearchParams(location.search).has('neuf');
const resources: Resource[] = ROWS.map(([name, mean, longest, memory, sent, errors = 0]) => ({ name, state: 'started', mean, longest, memory: memory * MB, sent: fresh ? 0 : sent * KB, errors: fresh ? 0 : errors }));
for (const name of ['snow-event', 'summer-beach']) resources.push({ name, state: 'stopped', mean: 0, longest: 0, memory: 0, sent: 0, errors: 0 });

const base = resources.map((r) => ({ ...r }));
function live(): Resource[] {
  resources.forEach((r, i) => {
    if (r.state !== 'started') return;
    [r.mean, r.longest, r.sent] = [Math.round(around(base[i].mean)), Math.round(around(base[i].longest, 0.03)), Math.round(around(base[i].sent))];
  });
  return resources.map((r) => ({ ...r }));
}
const sum = (pick: (r: Resource) => number) => resources.reduce((n, r) => n + pick(r), 0);
function numbers(at: number): Numbers {
  return {
    at, players: fresh ? 0 : online.length, max: 200, waiting: fresh ? 0 : 4, busy: around((sum((r) => r.mean) * 60) / 1e6, 0.12), longest: Math.round(around(13_800, 0.15)),
    sent: fresh ? { resources: 0, game: 0, files: 0 } : { resources: around(sum((r) => r.sent)), game: around(640 * KB), files: around(38 * KB, 0.5) }, trip: fresh ? 0 : around(45), lost: fresh ? 0 : 0.002, memory: 1.4 * 1024 * MB,
  };
}

const whys: Record<string, Why> = {
  garage: {
    resource: 'garage', at: ago(2), seconds: 10,
    time: [
      { where: 'sv_garage.lua:212', kind: 'thread', rate: 60, each: 4610, share: 0.9 },
      { where: 'garage:store', kind: 'event', rate: 1.2, each: 11020, share: 0.05 },
      { where: 'sv_garage.lua:88', kind: 'thread', rate: 10, each: 1060, share: 0.04 },
    ],
    sends: [
      { name: 'garage:list', kind: 'event', rate: 12, players: 143, bytes: 806 * KB },
      { name: 'Entity.state.plate', kind: 'state', rate: 1.4, players: 143, bytes: 24 * KB },
      { name: 'garage:stored', kind: 'event', rate: 1.2, players: 1, bytes: 3 * KB },
    ],
  },
  housing: {
    resource: 'housing', at: ago(6), seconds: 10,
    time: [{ where: 'housing:enter', kind: 'event', rate: 0.6, each: 12410, share: 0.71 }, { where: 'sv_rent.lua:40', kind: 'thread', rate: 1, each: 2600, share: 0.25 }],
    sends: [{ name: 'housing:furniture', kind: 'event', rate: 0.6, players: 1, bytes: 12 * KB }],
  },
};
/** Ce qu'une mesure trouve dans une ressource sans histoire. */
const quiet = (r: Resource): Why => ({
  resource: r.name, at: Date.now(), seconds: 10,
  time: [{ where: `sv_${r.name.replace('-', '_')}.lua:31`, kind: 'thread', rate: 1, each: r.mean * 40, share: 0.8 }, { where: `${r.name}:use`, kind: 'event', rate: 0.4, each: r.mean * 20, share: 0.2 }],
  sends: r.sent ? [{ name: `${r.name}:update`, kind: 'event', rate: 2, players: 6, bytes: r.sent }] : [],
});

let id = 0;
const line = (at: number, level: Line['level'], from: string, text: string): Line => ({ id: id++, at, level, from, text });
const lines: Line[] = [
  line(ago(64), 'info', '', 'Sunset City is open on port 30121 (143 players of 200)'),
  line(ago(41), 'typed', 'Zoé', 'say Server restart at 6:00'),
  line(ago(36), 'info', 'market', 'prices updated, 212 items'),
  line(ago(31), 'info', '', 'Inès (97) joined'),
  line(ago(24), 'info', 'bank', 'salaries paid to 118 players'),
  line(ago(21), 'alert', 'garage', '11.0 ms in one tick, thread at sv_garage.lua:212 (budget: 10 ms)'),
  line(ago(16), 'info', '', 'Marc (95) left: connection lost'),
  line(ago(12), 'info', '', 'Hugo (98) joined'),
  line(ago(9), 'error', 'garage', "sv_garage.lua:143: attempt to index nil with 'plate'\n  in event garage:store (player 87)"),
  line(ago(4), 'info', '', 'Nora (101) joined'),
  line(ago(1, 50), 'info', '', 'Karim (87) joined'),
  line(ago(1, 31), 'alert', 'garage', '11.0 ms in one tick, thread at sv_garage.lua:212 (budget: 10 ms)'),
  line(ago(1), 'info', 'characters', 'saved, 143 characters'),
  line(ago(0, 22), 'typed', 'Zoé', 'restart weather'),
  line(ago(0, 21), 'info', 'weather', 'restarted in 12 ms'),
];
const deeds: Deed[] = [
  { at: ago(0, 22), who: 'Zoé', what: 'command', detail: 'restart weather' },
  { at: ago(6), who: 'Zoé', what: 'entry', detail: '' },
  { at: ago(41), who: 'Zoé', what: 'command', detail: 'say Server restart at 6:00' },
  { at: ago(190), who: 'Hassan', what: 'kick', detail: 'Tom R.: Micro ouvert, prévenu deux fois.' },
  { at: ago(1014), who: '', what: 'crash', detail: '', report: 'crash-2026-12-24_04-12-08.txt' },
  { at: ago(1506), who: 'Hassan', what: 'command', detail: 'ensure casino' },
  { at: ago(4564), who: 'Zoé', what: 'restart', detail: '' },
  { at: ago(4570), who: 'Zoé', what: 'entry', detail: '' },
];

const hours = [96, 88, 71, 52, 38, 27, 19, 15, 14, 17, 24, 33, 46, 58, 66, 74, 83, 97, 112, 128, 139, 151, 148, 143];
const yesterday = [90, 84, 69, 55, 41, 30, 22, 16, 13, 15, 21, 30, 41, 55, 61, 70, 79, 90, 104, 119, 131, 129, 112, 97];
const smooth = (h: number[]) => Array.from({ length: 144 }, (_, i) => {
  const at = (i / 143) * (h.length - 1), k = Math.min(h.length - 2, Math.floor(at));
  return Math.round(h[k] + (h[k + 1] - h[k]) * (at - k) + (random() - 0.5) * 3);
});

// Nom, minutes depuis l'arrivée, aller et retour, heures de jeu, première visite il y a tant de jours.
const PEOPLE: [string, number, number, number, number][] = [
  ['Karim', 72, 38, 212, 113], ['Lina', 54, 41, 87, 64], ['Tom', 40, 212, 3, 2], ['Aïcha', 38, 29, 540, 190], ['Marc', 31, 52, 19, 21], ['Inès', 22, 33, 1, 1], ['Hugo', 12, 47, 64, 40], ['Nora', 4, 36, 0.07, 0],
  ['Yanis', 141, 44, 330, 150], ['Chloé', 126, 31, 148, 71], ['Mehdi', 118, 58, 92, 48], ['Sarah', 109, 40, 265, 122], ['Lucas', 97, 63, 41, 30], ['Emma', 88, 35, 176, 95], ['Omar', 83, 49, 58, 27], ['Jade', 77, 28, 402, 171],
];
// De quoi remplir la ville : les mêmes prénoms, avec un nom de plus.
const MORE = 'Adam Alice Amine Anna Arthur Axel Camille Diego Elif Enzo Fatou Gabin Hana Ibrahim Ilyes Iris Jules Kenza Leïla Liam Louise Malik Manon Maya Milo Moussa Nathan Noé Nour Pablo Rayan Rose Sacha Salomé Théo Tiago Victor Yasmine Zineb'.split(' ');
const LAST = ['', ' M.', ' R.', ' K.'];
for (let i = 0; PEOPLE.length < 143; i++) PEOPLE.push([MORE[i % MORE.length] + LAST[Math.floor(i / MORE.length)], Math.round(3 + random() * 260), Math.round(22 + random() * 70), Math.round(random() * 300), Math.round(1 + random() * 180)]);
const hex = () => `macca:${Array.from({ length: 8 }, () => Math.floor(random() * 65536).toString(16).padStart(4, '0')).join('')}`;
const HOUR = 3_600_000;
const online: Player[] = PEOPLE.map(([name, here, trip, played, days], i) => ({ id: 87 + i, name, who: hex(), since: ago(here), trip, played: played * HOUR, first: ago(days * 1440 + here) }));
// Une première visite, et un joueur dont l'identité n'a pas pu se prouver.
[online[7].first, online[7].played] = [online[7].since, 0];
online.push({ id: 87 + online.length, name: 'Visiteur', since: ago(2), trip: 61 });
const GONE: [string, number, number][] = [['Bastien', 95, 12], ['Léa', 210, 77], ['Samir', 330, 140], ['Zack', 2900, 6], ['Clara', 4100, 33]];
/** `?foule` : un serveur que douze mille personnes ont déjà visité. */
const crowd = new URLSearchParams(location.search).has('foule') ? 12_431 : GONE.length;
const gone: Player[] = Array.from({ length: crowd }, (_, i) => {
  const [name, left, played] = GONE[i] ?? [`${MORE[i % MORE.length]} ${i}`, 4_100 + i * 7, i % 200];
  return { name, who: hex(), since: ago(left), played: played * HOUR, first: ago(left + 40_000) };
});
const pasts: Record<string, Past[]> = {
  [whose(online[0])]: [
    { at: ago(17_400), what: 'warned', by: 'Zoé (identifier.macca:7f3a9c21e04b)', reason: 'Pas de véhicule dans la zone verte.' },
    { at: ago(73_000), what: 'kicked', by: 'Hassan (player 12)', reason: 'Micro ouvert, prévenu deux fois.' },
  ],
};
const speed: Player = { name: 'xX_Speed_Xx', who: hex(), since: ago(1900), played: 1.6 * HOUR, first: ago(2200), banned: { at: ago(1899), until: ago(1899) + 7 * 24 * HOUR, reason: 'Véhicules jetés sur le marché, après deux avertissements.', by: 'Hassan (player 12)' } };
gone.splice(3, 0, speed);
pasts[speed.who!] = [
  { ...speed.banned!, what: 'banned' },
  { at: ago(1960), what: 'warned', by: 'console', reason: 'Dernier avertissement avant le ban.' },
];
// Un bannissement posé dans la console, sur une adresse : personne ne sait qui c'est.
const address: Player = { name: '', who: 'ip:203.0.113.7', banned: { at: ago(9_000), reason: '', by: 'console' } };
const schedule = { hours: ['06:00'], next: (() => { const d = new Date(NOW); d.setHours(6, 0, 0, 0); return d.getTime() + (d.getTime() <= NOW ? 86_400_000 : 0); })() };
/** Ce que le serveur saura faire à l'étape 2 : la page le montre dès qu'il le dit. */
const next = new URLSearchParams(location.search).get('etape') !== '1';

const commands = ['announce', 'ban', 'bans', 'ensure', 'eventmon', 'help', 'kick', 'players', 'profiler', 'quit', 'refresh', 'resmon', 'resources', 'restart', 'say', 'set', 'start', 'status', 'stop', 'unban', 'warn', 'why'];
const you = new URLSearchParams(location.search).get('you') ?? 'Zoé';
/** `?arret=settings` ou `gave_up` : un serveur qui s'est arrêté seul et qui attend quelqu'un. */
const held = new URLSearchParams(location.search).get('arret') as 'settings' | 'gave_up' | null;
if (held) deeds.unshift({ at: ago(3), who: '', what: held, detail: '' });
/** `?demain` : un serveur plus récent que la page, qui emploie des mots qu'elle ne connaît pas. */
const tomorrow = new URLSearchParams(location.search).has('demain');
if (tomorrow) {
  deeds.unshift({ at: ago(1), who: 'Zoé', what: 'teleport', detail: 'Karim' } as unknown as Deed);
  Object.assign(whys.garage.time[0], { kind: 'dream' });
}
/** `?droits=peu` : un administrateur qui n'a que quelques commandes ; `?droits=regard` : il regarde. */
const rights = new URLSearchParams(location.search).get('droits');
const me = you ? { name: you, quit: !rights, commands: rights === 'regard' ? [] : rights === 'peu' ? ['kick', 'restart'] : commands } : null;
/** `?ferme=UDP,TCP` : le pare-feu de Windows ferme le port aux joueurs ; `?ferme=TCP`, aux fichiers seulement. `&refus=consent`, `ruled`, `other` : Windows répond non la première fois. */
const shut = new URLSearchParams(location.search).get('ferme')?.split(',') ?? [];
let refusal = (new URLSearchParams(location.search).get('refus') ?? '') as Status['asked'];
/** `?version=recommandee`, `derniere` : ce qu'est la version de ce serveur ; `ancienne` : la recommandée est plus récente. */
const kept = new URLSearchParams(location.search).get('version');
const standing: Partial<Status> = kept === 'recommandee' ? { mark: 'recommended', newer: '0.8.4', newer_mark: 'latest' } : kept === 'derniere' ? { mark: 'latest', newer: null } : { newer: '0.8.2', newer_mark: kept === 'ancienne' ? 'recommended' : 'latest' };
const status: Status = { port: 30121, shut, asked: '', name: 'Sunset City', version: kept === 'recommandee' ? '0.8.2' : kept === 'derniere' ? '0.8.4' : '0.8.1', state: held ? 'stopped' : 'running', since: held ? ago(3) : ago(3 * 1440 + 244), ...standing, commands, can: next ? ['online', 'history', 'warn', 'announce', 'schedule'] : ['online', 'history'] };

function answer(what: Ask) {
  const at = Date.now();
  if (what.do === 'command') {
    told({ lines: [line(at, 'typed', you, what.line)] });
    told({ deeds: [{ at, who: you, what: 'command', detail: what.line }] });
    const [verb, name] = what.line.split(/\s+/);
    const r = resources.find((x) => x.name === name);
    if (r && ['restart', 'start', 'ensure', 'stop'].includes(verb)) {
      r.state = verb === 'stop' ? 'stopped' : 'started';
      told({ resources: live() });
      setTimeout(() => told({ lines: [line(Date.now(), 'info', r.name, verb === 'stop' ? 'stopped' : 'restarted in 14 ms')] }), 200);
    }
  } else if (what.do === 'warn' || what.do === 'kick' || what.do === 'ban' || what.do === 'unban') {
    const p = [...online, ...gone, address].find((x) => whose(x) === what.who)!;
    const done = { warn: 'warned', kick: 'kicked', ban: 'banned', unban: 'unbanned' } as const;
    const past: Past = { at, what: done[what.do], by: `${you} (identifier.macca:7f3a9c21e04b)`, reason: what.reason, ...(what.hours ? { until: at + what.hours * HOUR } : {}) };
    if (p.who) pasts[p.who] = [past, ...(pasts[p.who] ?? [])];
    if (what.do === 'ban') p.banned = past;
    if (what.do === 'unban') delete p.banned;
    const leaves = p.id !== undefined && (what.do === 'kick' || what.do === 'ban');
    if (leaves) {
      online.splice(online.indexOf(p), 1);
      if (p.who) gone.unshift({ ...p, id: undefined, trip: undefined, since: at, played: (p.played ?? 0) + at - p.since! });
    }
    told({ came: [], went: leaves ? [p.id!] : [], decided: p.who ? [{ ...past, who: p.who }] : [] });
    told({ deeds: [{ at, who: you, what: what.do, detail: `${p.name || what.who}${what.reason && `: ${what.reason}`}` }] });
  } else if (what.do === 'announce') {
    told({ deeds: [{ at, who: you, what: 'command', detail: `announce ${what.text}` }], lines: [line(at, 'typed', you, `announce ${what.text}`)] });
  } else if (what.do === 'schedule' || what.do === 'skip') {
    if (what.do === 'schedule') schedule.hours = what.hours;
    const from = what.do === 'skip' ? schedule.next : at;
    const times = [0, 1, 2].flatMap((day) => schedule.hours.map((h) => { const d = new Date(at + day * 86_400_000); d.setHours(+h.slice(0, 2), +h.slice(3), 0, 0); return d.getTime(); }));
    schedule.next = Math.min(...times.filter((x) => x > from!));
    told({ schedule: schedule.hours.length ? { ...schedule } : { hours: [] } });
  } else if (what.do === 'why') {
    told({ measuring: { resource: what.resource, until: at + 10_000 } });
    setTimeout(() => told({ why: whys[what.resource] ? { ...whys[what.resource], at: Date.now() } : quiet(resources.find((r) => r.name === what.resource)!) }), 10_000);
  } else if (what.do === 'open_port') {
    status.asked = 'waiting';
    told({ status: { ...status } });
    setTimeout(() => {
      [status.asked, refusal] = [refusal, ''];
      if (!status.asked) status.shut = [];
      told({ status: { ...status }, deeds: status.asked ? [] : [{ at: Date.now(), who: you, what: 'port', detail: '30121' }] });
    }, 4000);
  } else {
    told({ deeds: [{ at, who: you, what: what.do, detail: '' }] });
    told({ status: { ...status, state: what.do === 'start' ? 'starting' : 'stopping', since: at } });
    setTimeout(() => told({ status: { ...status, state: what.do === 'stop' ? 'stopped' : 'running', since: Date.now() } }), 2500);
  }
}

export const demo: Wire = {
  open() {
    const asked = new URLSearchParams(location.search).get('theme');
    if (asked && (asked === 'dark') !== theme.dark) turn();
    if (new URLSearchParams(location.search).has('out')) return Promise.resolve(false);
    told({
      all: {
        me, status, resources: live(), measuring: null, lines, deeds, online: online.map((p) => ({ ...p })), schedule,
        day: fresh ? { today: Array(144).fill(null), before: Array(144).fill(null) } : { today: smooth(hours), before: smooth(yesterday) },
        numbers: Array.from({ length: 300 }, (_, i) => numbers(NOW - (299 - i) * 1000)),
      },
    });
    told({ why: whys.garage });
    if (!fixed) {
      setInterval(() => alive() && told({ numbers: numbers(Date.now()) }), 1000);
      setInterval(() => alive() && told({ resources: live() }), 2000);
    }
    return Promise.resolve(true);
  },
  ask(what) {
    answer(what);
    return Promise.resolve();
  },
  find(what) {
    if (what.do === 'player') {
      const player = [...online, ...gone].find((p) => p.who === what.who);
      return Promise.resolve({ player, banned: player?.banned, past: pasts[what.who] ?? [] });
    }
    const all = what.do === 'gone' ? gone : [...gone, address].filter((p) => p.banned);
    const list = all.filter((p) => p.name.toLowerCase().includes(what.words) || whose(p).split(':')[1].startsWith(what.words));
    return Promise.resolve<Found>({ count: list.length, list: list.slice(0, 200).map((p) => ({ ...p })) });
  },
  report: () =>
    Promise.resolve('2026-12-24 04:12:08\nThe server stopped with the code -1073741819 (0xC0000005).\n\n2026-12-24 04:11:52 INFO  characters: saved, 38 characters\n2026-12-24 04:12:07 WARN  the server thread is 4210 ms behind its scheduled tick\n'),
};
