# JavaScript and TypeScript

A resource can be written in JavaScript instead of Lua, or have both. A file that ends in `.js` is JavaScript; everything else of the resource stays the same (`manifest.lua`, sides,
events, exports, web page).

```lua
-- manifest.lua
name 'garage'
client_script 'client.js'
server_script 'server.js'
```

```js
// client.js
RegisterCommand('car', async (source, [model = 'akane']) => {
  const me = PlayerPedId();
  const { x, y, z } = GetEntityCoords(me);
  const car = await CreateVehicle(model, [x + 2, y, z], GetEntityHeading(me), true);
  if (!car) return; // 0: it could not be created, the console says why
  SetPedIntoVehicle(me, car, -1);
  emitNet('garage:out', model);
});
```

```js
// server.js
onNet('garage:out', (model) => {
  const player = source; // before any await
  console.log(`${GetPlayerName(player)} took out ${model}`);
  Player(player).state.set('lastCar', model, true);
});
```

In game, open the F8 console and type `car`, or `car cypher`, without a `/`. The `-1` is the driver's seat; the passengers start at `0`.

## The functions are those of Lua

Every page of the [reference](../reference/) is valid in JavaScript: same names, same arguments in the same order, same units, same entity numbers. Only the values change clothes:

| In Lua | In JavaScript |
|---|---|
| `nil` | `null` (and `undefined` when you give it) |
| `vector3(x, y, z)` | `[x, y, z]`, `{ x, y, z }` or `new Vector3(x, y, z)`. What a function gives back is a `Vector3`: an array you also read by `.x`, `.y`, `.z` |
| several results: `local found, z = ...` | an array: `const [found, z] = ...`; with nothing to give, an array of `null` |
| a list, a table | an array, an object (copied) |
| a function | a function; it can be given to a Lua resource and called from there |
| a table of settings | an object: `PlayEntityScriptedAnim(ped, { dict, clip, overlay: true })` |

`Vector3` has a few helpers: `a.distance(b)`, `a.distance2d(b)`, `a.add(b)`, `a.sub(b)`, `a.mul(n)`.

## Waiting

Lua waits inside a thread. JavaScript waits with promises: put `await` in an `async` function.

- `await Wait(ms)` (also `Delay`) goes on later; `await Wait(0)`: at the next frame.
- What takes several frames always gives a promise: `CreateVehicle`, `CreatePed`, `CreateObject`, `SetPlayerModel`, `PerformHttpRequestAwait`, `Database.query` and the others of
  `Database` and `Sqlite`.
- `setTick(f)` runs `f` at every frame, `clearTick(id)` stops it. An `async` tick finishes before it runs again.
- `setTimeout`, `setInterval`, `setImmediate` and their `clear...` are there.

A forgotten `await` is told on the console as soon as the promise is given to a function of the game: "a promise was given: put `await` in front of it".

## Databases

`Database` and `Sqlite` are those of [Lua](lua-api.md#databases), and give promises. Name the parts of a step to say how many rows it must change:

```js
const bought = await Database.transaction([
  { sql: 'UPDATE players SET money = money - ? WHERE id = ? AND money >= ?', values: [price, id, price], changes: 1 },
  { sql: 'INSERT INTO cars (owner, model) VALUES (?, ?)', values: [id, 'akane'] },
]);
if (!bought) return emitNet('shop:refused', player); // not enough money: nothing changed
```

- It gives `true` or `false`. With a second argument `{ detail: true }`, it gives `[false, 1]`: the number of the step that stopped it.
- `null` in the values is an empty value of the database. `undefined` is an error: a forgotten variable never becomes an empty value.

## Events, commands, exports, states

| Function | What it does |
|---|---|
| `on(name, f)`, `onNet(name, f)` | listen to an event of this side, of the other side |
| `emit(name, ...)` | fires an event on this side |
| `emitNet(name, ...)` on the client, `emitNet(name, player, ...)` on the server | sends it to the other side; player `-1`: everyone |
| `removeEventListener(name, f)` | stops listening |
| `RegisterCommand(name, (source, args, raw) => ..., restricted)` | a command |
| `exports('name', f)` | gives a function to the other resources; an `async` one is awaited by its caller, Lua included |
| `exports['other-resource'].name(...)` | calls one of theirs: its value, or a promise when it waits. `await` works for both |
| `GlobalState.key`, `Player(id).state.key`, `Entity(e).state.key`, `LocalPlayer.state.key` | the shared states; `.set(key, value, true)` to send to everyone |
| `SendNUIMessage(object)`, `RegisterNUICallback(name, (data, cb) => ...)` | the web page of the resource |
| `fetch(url, { method, headers, body })` | on the server: asks a web address, as in a browser (`status`, `ok`, `headers.get()`, `text()`, `json()`) |

The Lua names (`AddEventHandler`, `TriggerServerEvent`...) work too. As in Lua, `source` is only good until the first `await`: keep it in a constant.

## TypeScript

To start from something that works, copy [`macca-example-typescript`](<../../server/resources/[examples]/macca-example-typescript/README.md>): scripts of the two sides and a page in Svelte, built by one command.

Macca runs JavaScript. TypeScript is turned into JavaScript by a tool before the resource is delivered, and Macca gives the types of all its functions, with their descriptions in the editor:
[`types/client.d.ts`](../../types/client.d.ts) and [`types/server.d.ts`](../../types/server.d.ts). Copy [`types/runtime.d.ts`](../../types/runtime.d.ts) next to them: both need it.

```jsonc
// client/tsconfig.json
{
  "compilerOptions": { "target": "ES2023", "lib": ["ES2023"], "strict": true, "types": [] },
  "include": ["**/*.ts", "../types/client.d.ts"]
}
```

With [Vite](https://vite.dev) or [esbuild](https://esbuild.github.io), make **one file per side, without `import` or `export` left in it** (`format: 'iife'`):

```sh
esbuild client/main.ts --bundle --format=iife --target=es2023 --outfile=client.js
```

Libraries that only compute work (dates, maths, validation...). Those that need Node (`fs`, `http`...) or a browser (`window`, `document`, `URL`) do not. Your web page is another matter: it is a real
browser, where Svelte, React or Vue work as usual ([Web interface](lua-api.md#11-web-interface-nui)).

## What to know

- The files of a side share their global variables, in the order of the manifest, like `<script>` tags of a page. There is no `require` and no `import` between them: bundle.
- A resource can mix both languages. They talk to each other through events and exports, like two resources; the global functions a Lua file made before a `.js` file is read can be called from it.
- An error is written on the console with its file, its line and the calls that led to it. It does not stop the other files, nor the other resources.
- The same limits as Lua: a script that never gives the hand back is cut after 5 seconds; a loop of promises that waits for nothing stops the JavaScript of its resource; 512 MB per resource.
- The text of your scripts is not kept in the memory of the game: `toString()` of a function gives `[native code]`.
- A resource can hold 512 MB. The code that goes beyond it stops there with `out of memory`, and no `catch` holds that error; the rest of the resource goes on.
- The engine is QuickJS-ng (ES2025), without machine code: a heavy computation at every frame is faster in Lua. Calling the game costs about the same in both.
- `Macca.InvokeNative` with result markers, and `string.pack` blocks, stay for Lua: in JavaScript, give an object of settings or an `Uint8Array`.
