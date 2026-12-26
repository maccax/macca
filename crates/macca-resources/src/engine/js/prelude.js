// Les mots habituels en JavaScript, au-dessus du Lua de la ressource (`glue.lua`, reçu dans `lua`). Rend le prototype commun des vecteurs.
(function (lua) {
  'use strict';
  const own = (name, value) => Object.defineProperty(globalThis, name, { value, writable: true, configurable: true, enumerable: false });
  const words = (e) => (e instanceof Error ? e.message : String(e));

  // Une place : un tableau de deux à quatre nombres, qui se lit aussi par x, y, z, w. Le reste de ses fonctions et ses trois genres sont faits en Rust (`vector.rs`).
  class Vector extends Array {
    toString() { return `(${this.join(', ')})`; }
    toJSON() { const o = {}; for (let i = 0; i < this.length; i++) o['xyzw'[i]] = this[i]; return o; }
  }

  // ---- Attendre ----

  // Une fonction de Lua dans un fil : sa valeur si elle répond tout de suite, sinon une promesse. `spawn` : `lua.place` donne `[x, y, z]` comme une place, `lua.spawn` non.
  function ask(spawn, f, ...args) {
    let done = false, good, value, keep, refuse;
    spawn(f, (ok, ...all) => {
      [done, good, value] = [true, ok, ok && all.length > 1 ? all : all[0]];
      if (keep) good ? keep(value) : refuse(new Error(value));
    }, ...args);
    if (!done) return new Promise((a, b) => { [keep, refuse] = [a, b]; });
    if (good) return value;
    throw new Error(value);
  }
  // Toujours une promesse : un `await` oublié se voit le premier jour.
  const waits = (spawn, f) => async (...args) => ask(spawn, f, ...args);
  const Wait = (ms = 0) => new Promise((done) => { lua.SetTimeout(Math.max(0, +ms || 0), () => done()); });
  own('Wait', Wait);
  own('Delay', Wait);
  const layer = (where, name) => lua.member(where, name);
  for (const name of ['CreateVehicle', 'CreatePed', 'CreateObject', 'CreateObjectNoOffset', 'CreateWeaponObject', 'CreatePedPortrait', 'SetPlayerModel', 'PerformHttpRequestAwait']) {
    if (lua[name]) own(name, waits(lua.place, lua[name]));
  }
  for (const name of ['Database', 'Sqlite']) {
    if (!layer(name, 'query')) continue;
    const none = layer(name, 'null'), call = (k) => waits(lua.spawn, layer(name, k));
    // `null` s'écrit exprès : c'est une valeur vide de la base. `undefined`, une valeur oubliée, est une faute, même la dernière, que Lua ne verrait pas.
    const cells = (values) => {
      if (!Array.isArray(values)) return values;
      return Array.from(values, (v, i) => {
        if (v === undefined) throw new Error(`value ${i + 1} is undefined: write null for an empty value`);
        return v === null ? none : v;
      });
    };
    const simple = (k) => { const f = call(k); return async (sql, values) => f(sql, cells(values)); };
    const step = (s) => (Array.isArray(s) ? [s[0], cells(s[1])] : s && typeof s === 'object' ? { ...s, values: cells(s.values) } : s);
    const all = call('transaction');
    own(name, Object.freeze({
      null: none,
      query: simple('query'),
      single: simple('single'),
      execute: simple('execute'),
      // Un refus est `false`. Lua rend aussi l'étape : en JavaScript ce serait un tableau, toujours vrai, et `if (bought)` prendrait un refus pour un achat.
      async transaction(steps, options) {
        const answer = await all(Array.isArray(steps) ? steps.map(step) : steps);
        const list = Array.isArray(answer) ? answer : [answer];
        return options?.detail ? list : list[0];
      },
    }));
  }

  // ---- Le temps ----

  let last = 0;
  const timers = new Map(), ticks = new Map();
  const after = (id, ms, f) => timers.set(id, lua.SetTimeout(Math.max(0, +ms || 0), f));
  own('setTimeout', (f, ms, ...args) => { const id = ++last; after(id, ms, () => { timers.delete(id); f(...args); }); return id; });
  own('setInterval', (f, ms, ...args) => { const id = ++last; const again = () => after(id, ms, () => { again(); f(...args); }); again(); return id; });
  own('setImmediate', (f, ...args) => setTimeout(f, 0, ...args));
  for (const name of ['clearTimeout', 'clearInterval', 'clearImmediate']) {
    own(name, (id) => { if (timers.has(id)) { lua.ClearTimeout(timers.get(id)); timers.delete(id); } });
  }
  // À chaque image ; une fonction `async` finit avant de reprendre. Une faute se dit, et le tour suivant se fait.
  own('setTick', (f) => {
    const id = ++last, t = { on: true, busy: false, said: '', at: 0 };
    const wrong = (e) => {
      const text = words(e), now = Date.now();
      if (text !== t.said || now - t.at > 5000) { [t.said, t.at] = [text, now]; lua.fault('in setTick: ', e); }
    };
    ticks.set(id, t);
    lua.tick(() => {
      if (!t.on || t.busy) return !t.on;
      try {
        const r = f();
        if (r instanceof Promise) { t.busy = true; r.catch(wrong).finally(() => { t.busy = false; }); }
      } catch (e) { wrong(e); }
      return !t.on;
    });
    return id;
  });
  own('clearTick', (id) => { const t = ticks.get(id); if (t) { t.on = false; ticks.delete(id); } });

  // ---- Les événements ----

  // Comme en Lua, `source` est celui de l'événement en cours : à lire tout de suite, pas après un `await`.
  Object.defineProperty(globalThis, 'source', { get: () => lua.source(), set: () => {}, configurable: true });
  // « sp-a/sv.js:3: ReferenceError: … » : où, puis quoi.
  const where = (e) => {
    // Un script peut lancer n'importe quoi, même ce qui refuse de se lire (`Object.create(null)`) : la faute se dit quand même, ou celui qu'elle retient attendrait cinq minutes.
    let said = 'an error that has no text';
    try {
      said = String(e);
      const line = String(e?.stack ?? '').split('\n').find((l) => l && !l.includes('(prelude.js:'));
      const place = /(?:\(|at )([^()]+:\d+):\d+\)?$/.exec(line ?? '');
      return place ? `${place[1]}: ${said}` : said;
    } catch { return said; }
  };
  // `playerConnecting` : la porte attend aussi une fonction `async`. En faute après un `await`, elle laissait dehors, sans un mot, celui qu'elle retenait ; il est maintenant refusé aussitôt, comme en Lua (`prelude.lua`).
  const door = (f) => lua.awaited((done, ...args) => {
    const wrong = (e) => done(false, where(e));
    try {
      const r = f(...args);
      if (r instanceof Promise) r.then(() => done(true), wrong);
      else done(true);
    } catch (e) { wrong(e); }
  });
  const heard = new Map();
  const listen = (add) => (name, f) => {
    const handle = add(name, f && name === 'playerConnecting' ? door(f) : f);
    if (f) heard.set(f, [...(heard.get(f) ?? []), handle]);
    return handle;
  };
  const on = listen(lua.AddEventHandler), onNet = listen(lua.RegisterNetEvent);
  const off = (name, f) => {
    // Le gestionnaire que rend `on`, ou son nom et sa fonction.
    if (typeof name === 'object') return lua.RemoveEventHandler(name);
    const mine = heard.get(f) ?? [], [gone, kept] = [mine.filter((h) => h.name === name), mine.filter((h) => h.name !== name)];
    gone.forEach((h) => lua.RemoveEventHandler(h));
    kept.length ? heard.set(f, kept) : heard.delete(f);
  };
  const emitNet = lua.server ? lua.TriggerClientEvent : lua.TriggerServerEvent;
  for (const [name, f] of Object.entries({
    on, addEventListener: (name, f, net) => (net ? onNet : on)(name, f), AddEventHandler: on, onNet, addNetEventListener: onNet, RegisterNetEvent: onNet, RegisterServerEvent: onNet,
    removeEventListener: off, RemoveEventHandler: off, emit: lua.TriggerEvent, emitNet,
  })) own(name, f);
  for (const name of ['TriggerEvent', 'TriggerServerEvent', 'TriggerLatentServerEvent', 'TriggerClientEvent', 'TriggerLatentClientEvent', 'TriggerClientEventNear', 'TriggerClientEventInChannel',
    'SetStateBagValue', 'GetStateBagValue', 'AddStateBagChangeHandler', 'RegisterCommand', 'PerformHttpRequest']) {
    if (lua[name]) own(name, lua[name]);
  }
  if (lua.server) {
    own('getPlayers', lua.GetPlayers);
    own('getPlayerIdentifiers', lua.GetPlayerIdentifiers);
    // Une adresse du web, comme dans un navigateur ; sans réponse, une faute.
    own('fetch', async (url, { method = 'GET', headers = {}, body, timeout } = {}) => {
      const [status, text, received, why] = await PerformHttpRequestAwait(String(url), method, body, headers, { timeout });
      if (!status) throw new TypeError(`fetch: ${why ?? 'no answer'}`);
      const heads = new Map(Object.entries(received ?? {}).map(([k, v]) => [k.toLowerCase(), v]));
      return {
        url: String(url), status, ok: status >= 200 && status < 300,
        headers: { get: (name) => heads.get(name.toLowerCase()) ?? null, has: (name) => heads.has(name.toLowerCase()), forEach: (f) => heads.forEach(f), entries: () => heads.entries() },
        text: async () => text ?? '', json: async () => JSON.parse(text ?? ''),
      };
    });
  }

  // ---- Les autres ressources ----

  const answer = (f) => (done, ...args) => {
    let r;
    try { r = f(...args); } catch (e) { return void done(false, words(e)); }
    if (r instanceof Promise) r.then((v) => done(true, v), (e) => done(false, words(e)));
    else done(true, r);
  };
  const resources = new Map();
  own('exports', new Proxy((name, f) => lua.export(name, answer(f)), {
    get(_, resource) {
      if (typeof resource !== 'string') return undefined;
      if (!resources.has(resource)) {
        const known = new Map();
        resources.set(resource, new Proxy({}, {
          get(_, name) {
            if (typeof name !== 'string') return undefined;
            // Sa valeur si la fonction répond tout de suite, sinon une promesse : `await` va dans les deux cas.
            if (!known.has(name)) known.set(name, (...args) => ask(lua.spawn, lua.call_export, resource, name, ...args));
            return known.get(name);
          },
        }));
      }
      return resources.get(resource);
    },
  }));

  // ---- Les états attachés ----

  const state = (kind, id) => new Proxy({}, {
    get(_, key) {
      if (typeof key !== 'string') return undefined;
      if (key === 'set') return (k, v, replicated = false) => lua.state_set(kind, id, k, v, replicated);
      return lua.state_get(kind, id, key);
    },
    set(_, key, value) { lua.state_set(kind, id, key, value); return true; },
  });
  own('GlobalState', state('global'));
  own('Player', (id) => ({ state: state('player', id) }));
  own('Entity', (id) => ({ state: state('entity', id) }));
  if (!lua.server) own('LocalPlayer', { state: state('local') });

  // ---- La page web, la console, le reste ----

  if (!lua.server) {
    own('SendNuiMessage', lua.SendNuiMessage);
    own('SendNUIMessage', (message) => lua.SendNuiMessage(JSON.stringify(message)));
  }
  const show = (v, deep = 0) => {
    if (typeof v === 'string') return deep ? JSON.stringify(v) : v;
    if (typeof v === 'function') return `[Function ${v.name || 'anonymous'}]`;
    if (typeof v !== 'object' || v === null) return String(v);
    if (v instanceof Error) return v.stack ? `${v}\n${v.stack}` : String(v);
    if (v instanceof Vector) return String(v);
    if (deep > 4) return '…';
    if (v instanceof Map) return `Map ${show(Object.fromEntries(v), deep + 1)}`;
    if (v instanceof Set) return `Set ${show([...v], deep + 1)}`;
    if (Array.isArray(v)) return `[${v.map((x) => show(x, deep + 1)).join(', ')}]`;
    return `{ ${Object.entries(v).map(([k, x]) => `${k}: ${show(x, deep + 1)}`).join(', ')} }`;
  };
  const say = (...all) => lua.print(all.map((v) => show(v)).join(' '));
  own('console', { log: say, info: say, debug: say, trace: say, warn: (...all) => say('warning:', ...all), error: (...all) => lua.report(all.map((v) => show(v)).join(' ')) });
  own('print', say);
  own('global', globalThis);
  const table = new Proxy({}, { get: (_, name) => (typeof name === 'string' ? (name === 'Wait' ? Wait : layer('Macca', name)) : undefined) });
  own('Macca', table);
  own('Citizen', table);

  return Vector.prototype;
})
