# Resources

A resource adds something to the game without touching its files. It runs on a Macca server, and players receive its
client side when they join.

- What you can write: [the Lua API](../../docs/scripting/lua-api.md)
- What is missing today: [missing.md](../../docs/scripting/missing.md)

## A resource

```
my-resource/
  manifest.lua
  bootstrap/   sh_main.lua  cl_main.lua  sv_main.lua
  modules/     <feature>/cl_<feature>.lua  <feature>/sv_<feature>.lua
  stream/      your own models, textures and animations
```

`cl_` runs on the client, `sv_` on the server, `sh_` on both. Folders in brackets (`[scripts]`) are categories. What goes in `stream/`: [stream.md](../../docs/scripting/stream.md).

The resources that come with the server: `[macca]` (`macca-world`, `macca-seats`); `[examples]`, the admin menu and
examples to read and copy; `[optional]` (`macca-spawn`). The installer installs none of them unless you choose it. Once
installed they are yours: an update never touches them.

```lua
-- manifest.lua
name 'my-resource'
author 'You'
version '1.0.0'

shared_scripts { 'bootstrap/sh_main.lua' }
client_scripts { 'bootstrap/cl_main.lua', 'modules/**/cl_*.lua' }
server_scripts { 'bootstrap/sv_main.lua', 'modules/**/sv_*.lua' }
files { 'data/*.json' }   -- what the client may read
```

## Four rules

- **Never trust the client**: the server checks the type, the size and the right of everything it receives.
- `source` is only valid until the first `Wait`: keep it in a local variable.
- No `Wait(0)` loop without a reason: it costs every player at every frame.
- Events are named `<resource>:client:<action>` and `<resource>:server:<action>`.

## The examples

| Resource | What it shows | Type in the console |
|---|---|---|
| `macca-example-loop` | a thread that runs every frame | `frames` |
| `macca-example-exchange` | client and server talking | `say hello` |
| `macca-example-counter`, `macca-example-exports` | one resource using another | `count`, `count 9` |
| `macca-example-natives` | calling natives of the game | `position` |
| `macca-example-page` | a web page over the game | `page` |
| `macca-example-javascript` | the same in JavaScript: an `async` command, `await CreateVehicle`, a timer, an exchange with the server | `car akane`, `follow` (twice) |
| `macca-example-queue` | a queue at the door of a full server: order of arrival, priorities by right, a place kept for a minute after a lost connection or a restart of the server, even a crash | `queue` in the console of the server: it says who is waiting |
| `macca-example-notices` | what your team says to the players, over the game: an announcement, a warning they close themselves, a planned restart, in 25 languages | `announce hello` and `warn 1 slow down`, in the console of the server |
| `macca-example-voice` | a small sign while the player talks, uses their radio or changes how far they are heard, and when Windows refuses their microphone | nothing: with `setr voice_enabled 1` in `server.cfg`, close the console and hold N |
| `macca-example-typescript` | a garage in TypeScript with its page in Svelte; its `README.md` says how to build it | `garage` |
| `macca-admin-menu` | a complete resource: rights, an interface, the keyboard and the gamepad | F6, or RB then D-pad left |

After a change: `restart <name>` in the console of the server. A new resource: `refresh`, then `ensure <name>`. The console of the game (F8) takes these commands too, from a player who has the right: on your own PC, the two
commented lines of `permissions.cfg` give it.
