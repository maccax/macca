# Macca Lua API

What a resource can do, on the client and on the server. Resources run on a Macca server; players receive them when
they join in Multiplayer mode. Story mode runs the game alone, without resources.

- In JavaScript or TypeScript, the same functions: [javascript.md](javascript.md).
- What does not exist yet: [missing.md](missing.md).
- Each function and native, one by one: [the reference](../reference/README.md).
- A real object of the game in a character's hand, to drink, eat, smoke or read: [held-items.md](held-items.md).
- Your own models, textures and animations, and objects placed in the world: [stream.md](stream.md). Your own
  [vehicles](added-vehicles.md), [clothes](added-clothes.md), [weapons](added-weapons.md) and [interiors](added-interiors.md).
- Sign what you publish, so that others know it comes from you: [signing.md](signing.md).
- Examples to read and copy: the `[examples]` category of the server's resources.
- Older names are still accepted: `Citizen` (the same table as `Macca`), `fxmanifest.lua` (with
  `fx_version 'cerulean'`; `manifest.lua` wins when both exist).

## 1. The resource

A folder that contains a `manifest.lua`, in the server's `data/resources` folder or in a `[category]` folder (at
any depth). Its name is the name of its folder.

### `manifest.lua`

Lua run in a sandbox, where each word is a declaration.

| Key | What it does |
|---|---|
| `name`, `author`, `version`, `description` | metadata. Write `name` equal to the folder name; anything else is noted in the log without blocking. Neither the game (`game`) nor `lua54` is needed: a manifest from elsewhere that keeps them works the same |
| `shared_scripts`, `shared_script` | loaded on both sides, before the others |
| `client_scripts`, `client_script` | loaded on the client |
| `server_scripts`, `server_script` | loaded on the server |
| `files`, `file` | the files the client may read with `LoadResourceFile` |
| `dependencies`, `dependency` | resources to start before this one. An entry that starts with `/` is ignored |
| `editable_files`, `editable_file` | the files a server owner is meant to change: a [signed resource](signing.md) does not count them as modified |
| `data_scripts`, `data_script` | data scripts (prefix `dt_`): recognized, not run yet |
| `exports`, `server_exports` | the old declaration (a global function of the same name): accepted, with a note |
| any other word | free metadata, read with `GetResourceMetadata` |

- A list (`keys { 'a', 'b' }`) is stored under the singular key, item by item; `key 'value' { ... }` also stores
  `key_extra` (the table, as JSON).
- Wildcards in file lists: `*`, `?`, and `**` for any depth (`'modules/**/cl_*.lua'`). The files of a pattern are
  taken in name order; a file named twice is loaded once. A wildcard never takes a name that starts with a dot (`.git`, `.env`, a draft), nor what is inside such
  a folder: `files { '**/*' }` would give them to every player. Write the dot to take one: `'.well-known/*'`.
- `'@other-resource/path.lua'` loads a file of another resource into this one.
- A path never leaves the resource folder: `..`, absolute paths and drive letters are refused.
- What travels has limits ([`stream/`](stream.md) is counted apart, with its own). A file above 64 MB is not sent. A resource above 256 MB or 16,384 files, or a server above 4 GB, is
  refused by the game of every player: nobody can join. The server console says which one. A `node_modules` folder taken by `files { '**/*' }` is enough.

### `server.cfg`, `config_sv.cfg`, `config_cl.cfg`

At the root of the server's `data` folder: `server.cfg` (or the older `resources.cfg`), one command per line,
comments with `#` and `//`, double quotes for a value with spaces. `server.cfg` reads `config_sv.cfg` (the server's
settings) and `config_cl.cfg` (the settings it imposes on players, with `setr`). A new server also gets
`permissions.cfg` (the rights).

The commands a `.cfg` file takes (`ensure`, `start`, `stop`, `set`, `setr`, `sets`, `exec`, the rights) are in the
reference, one page each: [commands/](../reference/commands/) (those marked `cfg`). Every setting of the template
files has its page in [convars/](../reference/convars/), with its default and its values.

`exec` only reads a `.cfg` file of the `data` folder: no absolute path, no drive, no `.` or `..`. A loop or more
than eight nested `exec` are refused, with the file and the line. Public convar names are in English, in the
`domain_nameInCamelCase` style (for example `population_pedDensity`).

Resources start in file order, each after its dependencies. A missing dependency, or dependencies in a loop: the
resource does not start, and the log says why. Other server commands (`sv_hostname`...) are not read yet (a note in the
log).

### The two sides

Each resource has **two Lua states**: a client side and a server side. They share nothing and talk through network
events. The server side runs in the server program (`macca-server`), the client side in each player's game.

- **Client**: everything runs in the game's tick, once per frame, on the game thread.
- **Server**: its own thread; player events are handled as soon as they arrive, and threads (`Wait`) advance at each tick: 60 per second, or what
  `scripting_serverTickRate` says.

When a player joins, the server tells them which resources are running, and the client starts them in the same
order. `start`, `stop` and `restart` apply to both sides.

An error in a resource stops neither the other resources nor the game: it is written to the console and the log,
with the file and the line. A file with an error does not prevent the next files from loading.

A native can also fail inside the game, on something it did not expect. The game stays open, and your script gets an error, with the name of the native: `it failed inside the game...`. Its answer means nothing, so you do not get it, and
what it had to do may not be done: look at what you gave it (an entity far from the player, of another kind, already gone) rather than trying again. A native that
Macca had to cut short 20 times is no longer called, and gives the same error.

When a resource stops, Macca removes what it left in the game, after `onResourceStop`:

- its blips, prompts, scripted cameras, volumes, ground marks (`AddDecal`) and looped particle effects;
- its sounds, sound sets, films, and the audio scenes it started;
- the models it hid or swapped, which come back;
- what it loaded: animation dictionaries, particle files, walk styles (`RequestClipSet`), texture dictionaries, vehicle assets. One that
  another resource also asked for stays until that resource gives it back;
- the areas it closed: to walkers (`AddNavmeshBlockingObject`, `AddNavmeshBlockingVolume`), to scenarios
  (`AddScenarioBlockingVolume`), to the emergency services (`AddDispatchSpawnBlockingArea`); and its tracked points.

The game counts these places (100 sounds, 40 sound sets, 16 areas closed to the emergency services): give back what you no longer
need while your resource runs. What it created for everyone leaves with it too. A vehicle, a ped or an object created for
this player only stays: delete it yourself in `onResourceStop`.

## 2. Threads

| Function | Side | What it does |
|---|---|---|
| `CreateThread(f)`, `Macca.CreateThread(f)` | both | runs `f` in a thread, **at the next tick**; returns its number |
| `Wait(ms)`, `Macca.Wait(ms)` | both | yields for `ms` milliseconds; `Wait(0)`: until the next tick (on the client: the next frame) |
| `SetTimeout(ms, f)`, `Macca.SetTimeout` | both | runs `f` in `ms` milliseconds; returns a number |
| `ClearTimeout(number)`, `Macca.ClearTimeout` | both | cancels a timer, or a thread that has not started yet; returns `true` if it was cancelled |
| `Macca.CreateThreadNow(f)` | both | runs `f` now, until its first `Wait`; returns `true` if it waits |
| `Macca.Await(promise)` | both | waits for a promise (§ 9) |

- The body of a file cannot wait: `Wait` outside a thread is an error that says so.
- At each tick, a resource's due threads run in the order they started waiting, resources in start order. A thread
  created or put to wait during a tick does not run again in the same tick.
- Durations are real time: `Wait(1000)` lasts one second even if the game is paused.
- `ClearTimeout` can cancel a timer in the same resource until the callback starts, including
  when an earlier callback cancels it in the same tick. Once started, the callback can resume after `Wait`.

**An error ends its thread.** A `while true` that meets one error stops for good: the console says where, the rest of the resource goes on, and nothing starts that loop again. A loop that must last catches
its errors at each turn:

```lua
local function forever(ms, turn)
    CreateThread(function()
        while true do
            local ok, why = pcall(turn)
            if not ok then print(why) end
            Wait(ms)
        end
    end)
end

forever(500, function()
    -- one turn of the loop, which may wait too
end)
```

**The guard.** A script that never yields (a loop without `Wait`) is stopped after 5 seconds instead of freezing the
game. The faulty thread, handler, command or export is dropped, and the console says "script stopped" with the file
and the line; the other threads and resources go on. A `pcall` does not catch it: the guard takes control away from
the script, it does not raise an error. Two cases are exceptions, where Lua cannot take control away: the body of a
file (which is not in a thread) and a function called by the Lua library (`table.sort`, `string.gsub`, a
`__tostring`). There, the guard raises an ordinary error. The guard is meant for mistakes, not for a script that
tries to escape it. It costs nothing until it acts. On a PC that is too busy, the clock moves on without the script: it
is then stopped only once it has really computed for 2 seconds, or after 30 seconds, and the message says which.

**A wrong name.** The game says nothing when it does not know a name, and shows nothing. Macca says it once in the F8 console, with the line of your script: an animation dictionary, an effect
or a scenario the game does not have, an effect started the wrong way (looped or not), and the pieces of a weapon the game left out because they belong to another one.

```
[my-party] client.lua:12: StartParticleFxNonLoopedAtCoord: 'bulb_g_01' is a looped effect: start it with StartParticleFxLoopedAtCoord
```

**The budget.** A resource that takes more than 2 ms in one client tick (10 ms on the server) is reported on the
console, at most once every 5 seconds, with what took the most: a thread and the line where it stopped (its `Wait`),
an event, a command, a file being loaded.

```
[my-garage] took 6.40 ms in one tick (budget: 2.00 ms), 5.90 of them in a thread that stopped at client.lua:48
```

Everything between the previous `Wait` of this thread and line 48 took 5.90 ms: cut that work with a `Wait(0)`, or do
it less often.

On a computer that does too much at once, a script loses time without working: Windows or Linux gives the processor to another program, and the clock goes on. The message says it, and your script is not
the cause:

```
[my-garage] took 14.57 ms in one tick (budget: 10.00 ms), 14.50 of them in a thread that stopped at server.lua:48. The computer is busy: 13.10 ms were spent waiting for it, not working
```

`why <resource>` says the same thing over ten seconds.

**Memory.** The memory of one Lua state is capped at 512 MB: beyond that, a "not enough memory" error in the
resource, not a crash.

## 3. Local events

| Function | Side | What it does |
|---|---|---|
| `AddEventHandler(name, f)` | both | listens to an event; returns what removes it (`{ key = ..., name = ... }`) |
| `RemoveEventHandler(data)` | both | removes a handler |
| `TriggerEvent(name, ...)` | both | fires the event **on this side**, for every resource |
| `CancelEvent()` | both | in a handler: marks the event as cancelled |
| `WasEventCanceled()` | both | after `TriggerEvent`: `true` if a handler cancelled it |

- `TriggerEvent` is **immediate**: each handler runs right away, in its own thread (it may `Wait`), before
  `TriggerEvent` returns.
- `source` is `''` for a local event, and only during the part of the handler that runs right away: after a `Wait`,
  `source` is gone. **Always write `local player = source` on the first line.**
- Arguments are **copied**: numbers, strings (bytes included), booleans, `nil`, tables (a table with keys 1..n
  arrives as a list, others with their keys), vectors. A table changed by a handler does not change the sender's.
- A **function** passed as an argument arrives as a callable table (`type` returns `'table'`): calling it runs the
  function in the resource that gave it, arguments and results copied. This is what makes
  `TriggerEvent('lib:get', function(object) Lib = object end)` work.
- Resources are served in the order they started listening; a resource's handlers in the order they were added.
- A table that contains itself, a coroutine or a userdata as an argument: a Lua error at the `TriggerEvent` line.
- Nested calls from one resource to another (an event fired in a handler, and so on) are limited to 24 levels;
  beyond that the event is dropped, and the log says so.

## 4. Network events

| Function | Side | What it does |
|---|---|---|
| `RegisterNetEvent(name[, f])` | both | declares that the event may come from the other side; with `f`, also adds the handler |
| `RegisterServerEvent(name[, f])` | server | the same, under its older name |
| `TriggerServerEvent(name, ...)` | client | sends the event to the server |
| `TriggerClientEvent(name, target, ...)` | server | sends it to one player (their number, as a number or a string), or to all (`-1`) |
| `TriggerLatentServerEvent(name, rate, ...)` | client | the same, for a big load: it leaves in pieces, at `rate` bytes per second, and the event fires once everything has arrived |
| `TriggerLatentClientEvent(name, target, rate, ...)` | server | the same, to one player or to all (`-1`) |

- **An event from the other side is only delivered to resources that declared it with `RegisterNetEvent`.**
  Otherwise it is refused and logged (at most one line every 5 seconds per event).
- On the server, `source` is the number of the player who sent it; on the client, `source` is 65535.
- Arguments cross the network as msgpack.
- The server never trusts the client: check the type and the size of what you receive.
- A **function** does not cross the network: it arrives as `nil`, and the sender's log says so.
- An event (name and arguments) larger than 128 KiB is not sent, and the log says so. Beyond that, use a latent event.
- What waits for one player has a limit too: 2 MiB, or 8,192 messages. A script that sends more at once gets every player it writes to sent away, as if their connection was too slow
  (`outgoing queue full`). A latent event never does that.
- **Latent events** carry up to 8 MiB to a player and 2 MiB to the server. The other events pass between their pieces,
  so nothing waits behind them, and they may arrive after events sent later. All those on their way to one player
  share half of that player's budget (`network_playerBytesPerSecond`: 32,000 bytes per second by default), whatever
  the rate asked; a rate of 0 takes that whole half. One load is dropped if nothing more of it arrives for a minute.
  Under 4 KiB, or to a player whose Macca is older than 0.6.2, it is sent as an ordinary event.
- Rate limit per player: 50 events per second with a burst of 200, and 128 KiB per second with a burst of 384 KiB.
  Beyond that the event is refused and logged; **the player is not kicked**. A command that goes to the server counts like an event.

### Shared time and grouped sending

| Function | Side | What it does |
|---|---|---|
| `GetServerTick()` | both | the number of the server's last tick (60 per second by default: `set scripting_serverTickRate` in `config_sv.cfg`, from 30 to 120); on the client, the one received, extended with the clock; `nil` before the first answer |
| `GetNetworkTime()` | both | the session's shared time, in milliseconds (on the client: estimated with the server, monotonic); `nil` before the first answer |
| `GetNetworkTimeStatus()` | both | returns `nowMs, ageMs, rttMs, uncertaintyMs, live, correctionMs` from one clock reading, or only `nil` on a client without a session or a valid first reply |
| `GetPlayerRoutingBucket(player)` | server | the player's current instance, or `0` for an unknown player |
| `SetPlayerRoutingBucket(player, instance)` | server | moves a connected player and the entities they simulate to the given instance (an integer from 0 through 4294967295) |
| `TriggerClientEventNear(name, instance, x, y, z, radius, ...)` | server | the event, only to the players of the instance within `radius` meters of the point (a grid of 64 m cells, no Lua loop) |
| `JoinPlayerChannel(player, channel)`, `LeavePlayerChannel(player, channel)` | server | adds or removes a player from a named channel (for example `'police'`) |
| `TriggerClientEventInChannel(name, instance, channel, ...)` | server | the event, only to the players of the channel |

`GetNetworkTimeStatus()` reads the same session clock as `GetNetworkTime()` without sending
a probe. The server returns its current session time in milliseconds followed by
`0, 0, 0, true, 0`. The client rounds durations and error estimates up to whole milliseconds.

| Result | Meaning on the client |
| --- | --- |
| `nowMs` | Estimated session time rounded down to milliseconds. It stays available when the estimate stops advancing. |
| `ageMs` | Time since the last accepted clock reply reached this client. |
| `rttMs` | Round trip of that same probe, excluding the time spent processing it on the server. A delayed reply can have a small age and a large round trip. |
| `uncertaintyMs` | Maximum distance from the returned `nowMs` to either end of the time range compatible with the latest probes. This includes rounding, gradual clock correction and time lost during a freeze. |
| `live` | True while the local clock remains strictly before the extrapolation limit. Recent world updates can extend that limit without refreshing the probe. |
| `correctionMs` | Absolute difference between the clock before millisecond truncation and its current target. Includes any time lost during a freeze. A small value means the clock has nearly reached its estimate. It cannot detect a biased estimate. |

The range assumes that the two clocks run at the same rate and each direction takes
nonnegative time. It uses up to eight compatible replies from the eight seconds ending
at the latest reply. Persistent asymmetry can bias the estimate. A live clock can still
have substantial uncertainty.

For a shared start, have the server send the same future session time to each participant.
Check clock freshness and uncertainty against the activity's timing requirements before
using that time on the client. Recheck after a connection outage and let the server decide
what to do if the start has already passed. The server should validate results using its
own records.

Players start in instance 0. The server script can read a new assignment immediately. Entity visibility
follows on the world thread. A change removes the player's previous channel memberships. Assign the team
before subscribing it to a mission channel. Assigning the same instance again keeps those subscriptions.
The setter raises an error for a disconnected player or an invalid instance.

```lua
-- Server resource. The server chooses the participants and the instance.
local function startMission(players, instance)
    for _, id in ipairs(players) do
        SetPlayerRoutingBucket(id, instance)
        JoinPlayerChannel(id, 'team')
    end
    TriggerClientEventInChannel('mission:ready', instance, 'team', instance)
end
```

Nearby events use the last accepted character positions published for that instance. A player without
a position in the current instance receives no nearby events. Direct sends, broadcasts to `-1` and
`GlobalState` keep their existing scope. Only a server resource should decide who joins a mission.

An event sent to several players is **encoded once** and shared. A player only decodes it if one of their resources
declared it (`RegisterNetEvent`) and listens to it. `Wait` keeps its meaning: it counts client ticks (frames), not
server ticks.

## 5. Life cycle

The events the layer sends to resources (a resource starting or stopping, a player joining or leaving) are in the
reference, one page each, with their side, arguments and an example: [events/](../reference/events/).
A handler can cancel five of them with `CancelEvent()`: `onResourceStarting` (the resource does not start), `playerConnecting` (the player does
not come in), `entityCreating` (what the script of a player shows to everyone is removed), `weaponDamageEvent` (the hit never arrives) and
`explosionEvent` (the others never see it).

The **events of the game** (damage, boarding a vehicle, camera fades...) reach client resources in two ways: a handler
named after the event, which is the cheaper one, or `gameEventTriggered(name, data)` for all of them. Nothing is read
while nobody listens. `data` only holds the fields that are understood: [game-events/](../reference/game-events/).

Stopping a resource first stops the resources that depend on it; restarting it restarts them after. A resource may
restart or stop itself (`ExecuteCommand('restart ' .. GetCurrentResourceName())`): the running script finishes, and
the Lua state is destroyed after.

A resource can filter arrivals (an allow list, a queue) with [`playerConnecting`](../reference/events/playerConnecting.md):
refuse with a reason, or make the player wait and tell them why. They read it in the launcher, with the game closed; or on their loading screen, if the game is already open.

```lua
AddEventHandler('playerConnecting', function(playerName, setKickReason, deferrals)
    local player = source
    deferrals.defer()
    while #GetPlayers() >= GetConvarInt('network_maxPlayers', 64) do
        if not GetPlayerName(player) then return end -- they left
        deferrals.update('The server is full. Please wait for a place.')
        Wait(2000)
    end
    deferrals.done()
end)
```

Players who wait take no slot. A full server (`network_maxPlayers`) still lets `network_maxWaiting` more players knock, as long as a resource makes
them wait: a queue has nothing else to set. Nobody gets in without a slot: a player let through too early reads that the server is full. When the
resource restarts, those who were waiting knock again, in the order they connected; the example below also gives them their place in line back.
When you let in a player who waits in the launcher, their game starts: their slot is kept for them (`network_arrivalSeconds`), and `playerJoining` comes once they are in the game. Until then
`GetPlayerName(player)` still answers, so a queue knows they are on their way. `GetPlayers()` does not count them yet: when a queue lets in one player too many because of that, nobody is sent away. They keep
their turn, and the next slot is theirs.


A complete queue to copy: [`macca-example-queue`](<../../server/resources/[examples]/macca-example-queue/modules/queue/sv_queue.lua>), in order of
arrival, with priorities by right (`IsPlayerAceAllowed` already answers here), a place kept for a minute after a lost connection or a
restart of the server, and a text in the language of each player ([`GetPlayerLanguage`](../reference/functions/GetPlayerLanguage.md)).

After a `DropPlayer`, the player does not come back before the game is launched again.

## 6. Commands and the console

| Function | Side | What it does |
|---|---|---|
| `RegisterCommand(name, f, restricted)` | both | adds a command: `f(source, args, text)`; the name is case-insensitive |
| `ExecuteCommand(text)` | both | runs a command line |
| `RegisterKeyMapping(command, description, device, key)` | client | binds a command to a key of the keyboard (`'keyboard'`, `'F6'`), the mouse (`'mouse_button'`, `'MOUSE_RIGHT'`), its wheel (`'mouse_wheel'`, `'IOM_WHEEL_UP'`) or the gamepad (`'pad_digitalbutton'`, `'DPAD_UP'`), one per device: the key runs it as if typed in the console; `+name` on press, `-name` on release, which always follows, even if a page or the F8 console opened meanwhile |
| `GetKeyMappingKey(command, device)` | client | the key that runs the command right now, as the player reads it, then its name (`'RETURN'`, `'LB'`); `nil`: no key on this device |

- `args`: the words after the name of the command, so `args[1]` is `cypher` in `car cypher` (double quotes keep spaces); `text`: the whole line, its name included.
- To try one, type it in the F8 console of the game, without a `/`: `car cypher`.
- `source`: `0` on the client and for the server console; the player's number when the command comes from a client.
- A command the client does not know goes to the server.
- `restricted`: on the server, only a player with the right `command.<name>` may run it (see "Rights" below);
  without `restricted`, every player may, unless denied.
- `RegisterKeyMapping`: the key is a default. In the Settings menu of the game, the **Server key bindings** tab lists the keys of every resource, with
  your description; the player picks a line and presses another key (Delete gives yours back, Escape leaves it). The choice is kept on the
  player's computer for this server: to write the key on a page, ask `GetKeyMappingKey` each time you show it. An unknown key or device is written once in the log. Keys do nothing while the F8 console is open or a page has the focus: close F8 to try yours. The mouse and the gamepad need a launcher
  that passes their buttons on ([version 6 of its contract](../contracts/bridge-host.md#version-6)): `Macca.exe` does, since
  0.3.8, but not the wheel. The keyboard always works. [Names of the keys](../reference/functions/RegisterKeyMapping.md)

The game's F8 console, in Multiplayer mode, shows `print` output, errors and refusals, and takes commands. Commands
that manage resources go to the server, which allows them according to its rights; the server console, in its
window, takes the same commands:

Every command of the server console, of the F8 console and of the `.cfg` files is in the reference, one page each,
with where it works, the right it needs and an example: [commands/](../reference/commands/).

A line written by a resource starts with `[resource]` (client) or `[resource/server]`. Color codes (`^1`...`^9`) are
removed.

### Rights

The server keeps a rights list, the ACEs, filled by the cfg files (`permissions.cfg`, read by `server.cfg`) and by its
console.

| Command | What it does |
|---|---|
| `add_ace <principal> <object> allow` | allows the object to the principal; `deny` denies it |
| `remove_ace <principal> <object> allow` (or `deny`) | removes the entry |
| `add_principal <child> <parent>` | the child has everything the parent has |
| `remove_principal <child> <parent>` | removes the link |
| `test_ace <player number or principal> <object>` | tells whether they have it, and which lines decide |
| `list_aces [word]`, `list_principals [word]` | the list itself, or only the lines with that word |

- An object inherits from its parent: `command.restart` from `command`, then from the root, the empty object
  (`""`). Object names are case-insensitive; principal names are not.
- A principal inherits from its parents, step by step (a loop does no harm); `builtin.everyone` belongs to all.
- **A deny wins over everything**: `add_ace group.admin command allow` then `add_ace group.admin command.ban deny`
  give every command but `ban`.
- A player carries `player.<number>` and `identifier.<identifier>` for each of their identifiers: their address
  (`identifier.ip:127.0.0.1`) and, with a current client, their verified Macca identifier (`identifier.macca:...`).
  Give rights to the Macca
  identifier rather than to the address, which can change or be shared.
- `exec permissions.cfg`, typed in the server console, reads the file again while the server runs: new lines are given, and what
  the file no longer gives is taken back at once.
- A server command (`start`, `ensure`, `stop`, `restart`, `refresh`, `set`, `setr`, `sets`, `exec`, the seven rights
  commands, `kick`, `ban`, `unban` and `bans`) or a restricted resource command needs `command.<name>`; an open command passes unless denied
  (`add_ace identifier.ip:... command.me deny` closes it to that player).
- The server console has every right, and so does `ExecuteCommand` in a server script. `ExecuteCommand` in a client
  script goes to the server on behalf of the player.
- A refusal is told to the player in their F8 console (`server: access denied for command 'restart' (no permission
  command.restart)`) and written to the server log, at most once every five seconds per player and command. An
  unknown command is told to the player the same way.
- What a server command gives is told to the player who typed it: `server: garage stopped`, `server: garage started`, or why it
  did not work. When a file of the resource fails, the player reads that it did; the error itself stays in the server log.
- A player who has `command.add_ace` (or one of the three others that change the list) never changes a principal they carry, even by
  inheritance: they cannot give themselves anything at once. What they change is written to the server log. Giving
  them these rights still means trusting them with the list.
- Limits: 65,536 ACEs and as many links, names of at most 256 bytes; a check walks at most 1,024 principals (beyond
  that, it denies).

For development, on the server's PC (the two commented lines of the template `permissions.cfg`), the player who
connects from that PC gets every command, `restart` from their F8 console included:

```
add_principal identifier.ip:127.0.0.1 group.admin
add_ace group.admin command allow
```

### Kicks and bans

Nothing is automatic: a player is kicked or banned only by an admin (the server console, or a player with the
right) or by a server script.

- `ban <player> <duration> [reason]` bans the player's Macca identifier; without one (an old client), their address,
  and the answer warns that anyone sharing that address (a family, a box) is banned too. `ban <identifier> ...`
  bans an identifier directly (`macca:...`, `ip:...`), for a player who is not connected.
- Durations: `30m`, `12h`, `7d`, `2w`, or `perm`.
- A banned IP (`ip:...`) is turned away at the network handshake, before taking a slot or downloading resources.
- Connected players matching the ban leave at once; a banned player who comes back is refused before entering, and
  reads the reason, the end date (their own time) and the ban number, in the language of their launcher. `playerJoining` is never
  triggered for them.
- The list is kept in `data\bans.json` in the server folder, written whole after each change. An unreadable file is
  set aside, never overwritten.
- Scripts: `ExecuteCommand('ban macca:... 7d reason')`, `ExecuteCommand('unban #3')` in a server script (with the
  console's rights), and `DropPlayer(player, reason)` to kick. A resource can replace these commands with its own:
  `RegisterCommand('ban', ...)` takes precedence over the server's.

## 7. Exports

| Syntax | Side | What it does |
|---|---|---|
| `exports('name', f)` | both | offers `f` to the other resources of this side |
| `exports['resource']:name(...)`, `exports.resource:name(...)` | both | calls another resource's export **on the same side** |
| `GetInvokingResource()` | both | in an export or a callback: the name of the calling resource; otherwise `nil` |

- Arguments and results are copied (as for an event); several results are returned.
- A function passed as an argument can be called from the other resource (a callback).
- An export that waits makes the calling thread wait; it resumes with the result. Called outside a thread, it is an
  error that says so.
- An error in the export reaches the caller as a Lua error (`pcall` catches it), with the export's file and line.
- Each side has its own exports: a server export does not exist on the client.
- An unknown export is an error **when it is called**, not when `exports.resource.name` is read.
- If the called resource stops while the caller waits, the caller receives an error.
- Two resources calling each other in a loop: an error at the 24th level.

## 8. Convars

| Function | Side | What it does |
|---|---|---|
| `GetConvar(name, default)` | both | the value as a string, or `default` |
| `GetConvarInt(name, default)` | both | as an integer (`true` and `false` are 1 and 0), or `default` |
| `GetConvarBool(name, default)`, `GetConvarFloat(name, default)` | both | as a boolean, as a float |
| `SetConvar(name, value)`, `SetConvarServerInfo(name, value)` | server | sets a server convar |
| `SetConvarReplicated(name, value)` | server | sets a replicated convar: it reaches the clients at once |

The client only sees replicated convars (`setr`, `SetConvarReplicated`). There are no client-only convars. A replicated value holds 16 KiB at most:
`SetConvarReplicated` raises an error beyond that, and a longer `setr` stays on the server, whose console names it. For more, use the global state or an event.

### Global state

| Syntax | Side | What it does |
|---|---|---|
| `GlobalState.key` | both | reads a value of the global state; `nil` if it does not exist |
| `GlobalState.key = value`, `GlobalState:set('key', value, true)` | server | sets the value: it reaches every client at once; `nil` removes it |

Each read returns a **copy** (`GlobalState.t.x = 1` changes nothing: set the whole table again). The client reads and
does not write (an error says so). A value is limited like a network event (128 KiB), and all the states of the server
together hold 32 MiB (`scripting_stateBytes`): beyond that, writing raises an error.

A joining player receives the whole global state, and the state of each player who is there, before their first resource starts. It goes at the speed of the
files (`network_playerFileBytesPerSecond`), like a download, and each value that changes later goes to everyone: keep the big tables on the server, and send a player what they need with an event.

### States of players and entities

| Syntax | Side | What it does |
|---|---|---|
| `Player(serverId).state.key`, `Entity(entity).state.key` | both | reads a value attached to a player or an entity |
| `LocalPlayer.state.key` | client | the same, for yourself |
| `state.key = value` | both | writes it: for every player on the server, for your own game only on the client; `nil` removes it |
| `state:set(key, value, true)` | both | writes it for everyone |
| `AddStateBagChangeHandler(key, stateName, f)` | both | `f(stateName, key, value, source, replicated)` at each change |

```lua
-- server: it finds the car by itself. A player can send anything, the number of somebody else's car included.
local PUMP = vector3(-2031.6, -5686.0, 3.0)

RegisterNetEvent('garage:fill', function()
    local car = GetVehiclePedIsUsing(GetPlayerPed(source))
    if car == 0 or #(GetEntityCoords(car) - PUMP) > 8.0 then return end
    Entity(car).state.fuel = 100 -- take the money here, before
end)

-- client
AddStateBagChangeHandler('fuel', 'entity:', function(stateName, key, value)
    local car = GetEntityFromStateBagName(stateName)
    if car ~= 0 then print('fuel', value) end
end)
```

- The state of a player goes to **every player**, wherever they are, and a joining player receives them all. The state of
  an entity goes to the players who see it or simulate it: the others read `nil`, and receive it when they come near.
  Keep values small and do not write at every tick. The same value written twice is sent once.
- A client writes for everyone only on itself and on the entities it simulates, within the event limits: 256 keys and 128 KiB in all on one state (`scripting_playerStateBytes`). The server
  checks, and says in its log what it refuses. `set scripting_clientStateWrites 0` refuses them all. Never trust such a
  value for money or items: write those from the server.
- The state of a player leaves with them, the state of an entity a few seconds after it.

### What the server knows of an entity

On the server, `GetAllVehicles()` and `GetAllPeds()` list what the players share and what the scripts created, `GetAllObjects()` the objects of the
scripts, and these answer like on the client: `GetEntityCoords`, `GetEntityHeading`, `GetEntityRotation`, `GetEntityModel`, `GetEntityType`,
`GetVehiclePedIsUsing`, `GetPedInVehicleSeat`, `DoesEntityExist`. `NetworkGetEntityOwner` gives the player who simulates it. All of it comes from the games of the
players: good to check a position, not to prove one.

### Vehicles of the server

`CreateVehicle(model, x, y, z, heading)` also works in a server script, with no player around. The vehicle belongs to no
one: players see it when they come near, the one who drives it simulates it, and it stays where they leave it, even when
they leave the game.

```lua
local car = CreateVehicle('akane', vector3(-2031.6, -5686.0, 3.0), 90.0)
Entity(car).state.plate = 'MACCA 1'
-- later
DeleteEntity(car)
```

- The height is the one you give, then the vehicle drops onto its wheels: give one within two metres of the ground. Higher, it stays in the air.
- Returns the vehicle at once, to use right away in events and states.
- A resource that stops takes its vehicles with it.
- `DeleteEntity(vehicle)` removes any vehicle for everyone, also the one a player drives.

### Characters of the server

`CreatePed(type, model, x, y, z, heading)` works in a server script too, with no player around: a guard, a shopkeeper, a wave of enemies.

```lua
-- server
local guard = CreatePed(0, 's_m_x_di_privatesecurity_00', vector3(-2037.0, -5680.0, 3.0), 180.0)
SetPedRelationshipGroupHash(guard, 'my_guards')
CreateThread(function()
    while DoesEntityExist(guard) do
        TaskWanderInArea(guard, vector3(-2037.0, -5680.0, 3.0), 15.0, 3.0, 6.0, false)
        Wait(20000)
    end
end)
```

- **The game of the nearest player who sees it simulates it**: it works out its moves for everybody. When that player leaves, the game of the next one takes over; with nobody near, the ped keeps its place and waits.
- **Its orders** come from the server, with [the functions of this list](#natives-called-by-the-server): they return `false` while nobody simulates it, so give them again. Or from the client
  scripts of the resource, on the player where `NetworkHasControlOfEntity(ped)` is true: `GetEntityScript(ped)` tells them it is yours.
- It stays when players leave, until `DeleteEntity` or until the resource that created it stops. A game simulates at most 64 of them: the others stand still.

### Objects of the server

`CreateObject(model, x, y, z)` in a server script puts an object that every player sees when they come near: a barrier, a bag on the ground, a crate. It
stays where you put it, its collision kept, until `DeleteEntity`.

```lua
local cup = CreateObject('prop_am_cup_paper_01a', vector3(-2031.6, -5686.0, 2.0))
SetEntityHeading(cup, 90.0)               -- degrees, as everywhere
Entity(cup).state.owner = 'police'
-- later
DeleteEntity(cup)
```

- `SetEntityCoords`, `SetEntityHeading`, `SetEntityRotation`, `SetEntityVisible` and `SetEntityAlpha` change it for everyone; `FreezeEntityPosition` does
  nothing, it never moves by itself. `GetAllObjects()` lists them.
- The model is looked for in the game of each player: a name the game does not have shows nothing (the console of the player says so).
- A resource that stops takes its objects with it. 10,000 at most on a server; a player sees the 400 nearest.

### Natives called by the server

A server script can call these on an entity, with the same arguments as on the client: the game of the player who simulates
it makes the call.

```lua
local ped = GetPlayerPed(source)
FreezeEntityPosition(ped, true)
SetEntityCoords(ped, 120.0, -40.0, 8.0)
SetVehicleFixed(GetVehiclePedIsUsing(ped))
```

- On any entity: `SetEntityCoords`, `SetEntityCoordsNoOffset`, `SetEntityHeading`, `SetEntityRotation`, `SetEntityVelocity`,
  `SetEntityHealth`, `SetEntityInvincible`, `SetEntityVisible`, `SetEntityCollision`, `SetEntityAlpha`, `FreezeEntityPosition`,
  `ActivatePhysics`.
- On a vehicle: `SetVehicleDoorsLocked`, `SetVehicleDoorOpen`, `SetVehicleDoorShut`, `SetVehicleEngineOn`, `SetVehicleEngineHealth`,
  `SetVehicleBodyHealth`, `SetVehicleDirtLevel`, `SetVehicleFixed`, `SetVehicleUndriveable`, `SetVehicleForwardSpeed`,
  `SetVehicleOnGroundProperly`.
- On a ped: `SetPedIntoVehicle`, `TaskWarpPedIntoVehicle`, `TaskEnterVehicle`, `TaskLeaveAnyVehicle`, `ClearPedTasks`,
  `ClearPedTasksImmediately`, `ClearPedSecondaryTask`, `SetCurrentPedWeapon`, `SetPedCanRagdoll`, `ClearPedBloodDamage`,
  `ResurrectPed`, `ClearPlayerWantedLevel`.
- On a character of a script: `TaskGoToCoordAnyMeans`, `TaskGoToEntity`, `TaskFollowToOffsetOfEntity`, `TaskWanderStandard`, `TaskWanderInArea`, `TaskStandStill`,
  `TaskTurnPedToFaceEntity`, `TaskTurnPedToFaceCoord`, `TaskCombatPed`, `TaskHandsUp`, `TaskCower`, `TaskVehicleDriveToCoord`, `TaskVehicleDriveWander`,
  `SetBlockingOfNonTemporaryEvents`, `SetPedKeepTask`, `SetPedRelationshipGroupHash`, `SetPedAccuracy`, `SetPedCombatAbility`, `SetPedCombatAttributes`,
  `SetPedFleeAttributes`, `SetPedMaxMoveBlendRatio`, `ResetPedMaxMoveBlendRatio`, `SetPedMaxHealth`, `SetEntityMaxHealth`, `SetEntityCanBeDamaged`.
- They return true when the request was sent, and false when nobody simulates the entity: a vehicle of the server that nobody
  has driven yet does not move. Read the result a moment later, it takes the time of a round trip.
- Hidden or see-through (`SetEntityVisible`, `SetEntityAlpha`), a player or the vehicle they drive is so for the others too: an admin who watches, for
  example. `sync_opacity 0` turns that off, when none of your scripts hides players.
- Wet or sweaty (`SetPedWetnessAmount`, `SetPedSweat`, `ClearPedWetness`), a player is so for the others too, a few tenths of a second later: a
  shower, a gym. Water and rain already wet the copy of a swimming player by themselves. `sync_moisture 0` turns that off.
- Frozen in place (`FreezeEntityPosition`), a player or the vehicle they drive stays exactly there for the others too, even in the air or under the ground: a
  stage, a lift, the starting grid of a race. Turn or move a frozen vehicle a little at each frame (`SetEntityHeading`) and the others see it turn: a showroom.
- A wrong argument is an error in your script, on the server.
- The game of the player makes the call: a modified game can ignore it. Do not build a protection on it.

### Network IDs

The number of an entity on the client is only good in that game. `NetworkGetNetworkIdFromEntity(entity)` gives one that
is the same everywhere, and `NetworkGetEntityFromNetworkId(id)` finds the entity again (0 when it is not in your world).
On the server the two numbers are the same. `VehToNet`, `NetToVeh`, `PedToNet` and `NetToPed` are short names.

## 9. What every resource expects

### Writing

`print(...)` (values separated by a tab) and `Macca.Trace(text)` write a line. From a client script: in the F8 console, and in the log of the game. From a server script: in the window of the server, in its
[web console](../server/console.md), and in the file of the day, in `data/logs`; not in F8.

### Resources

| Function | Side | What it does |
|---|---|---|
| `GetCurrentResourceName()` | both | the resource's name |
| `IsDuplicityVersion()` | both | `true` on the server |
| `GetMaccaVersion()` | both | the version of Macca on this side, `'0.4.1'`; the function itself is `nil` before 0.4.1 |
| `GetResourceState(name)` | both | `'missing'`, `'stopped'`, `'starting'`, `'started'`, `'stopping'` (the state **on this side**) |
| `StartResource(name)`, `StopResource(name)` | server | starts or stops a resource, here and for every player; `false` if it could not start, or was not running |
| `GetNumResources()`, `GetResourceByFindIndex(i)` | both | the resources of the folder (`i` from 0) |
| `GetResourceMetadata(resource, key, i)`, `GetNumResourceMetadata(resource, key)` | both | the manifest's declarations |
| `GetResourcePath(resource)` | both | its folder |
| `LoadResourceFile(resource, path)` | both | the content of one of the resource's files, or `nil` |
| `SaveResourceFile(resource, path, data, length)` | server | writes a file in the resource folder; returns `true` or `false` |
| `GetGameTimer()` | both | milliseconds: game time on the client, time since launch on the server |

`LoadResourceFile` is the **only** way to read a file. The client only reads what the manifest gives it (`files { }`
and its scripts); the server reads any file of a resource. No path leaves the folder (`..`, absolute path, a link to
the outside: `nil`, and the log says so). 64 MiB at most per file.

### A script in several files

The files of the manifest share their global variables. To cut a script without globals, let each file return what it offers, and ask for it with `require`:

```lua
-- modules/money.lua
local money = {}
function money.format(n) return ('$%d'):format(n) end
return money
```

```lua
-- server.lua
local money = require 'modules.money'    -- modules/money.lua; 'modules/money.lua' works too
print(money.format(250))
```

- The file runs once per resource, at the first `require`: the next ones give back the same value. A file that returns nothing gives `true`.
- On the client, the manifest must give the file: `files { 'modules/*.lua' }`. Do not list it as a script too, it would run twice.
- `require '@other/modules.money'` reads the file of another resource and runs it in yours: a library, shared as code. Its variables stay yours, nothing is
  shared between the two resources.
- An error in the file comes out of `require`, with its own file and line, and the next `require` tries again. Two files that ask for each other get an
  error that says so.

### Databases

Three places keep things, and one resource can use all three. **Each piece of information lives in only one of them.**

| | For | Read by |
|---|---|---|
| KVP ([below](#stored-values-kvp)) | a setting, a counter | your resource |
| `Sqlite` | what you sort and search: a ranking, a history. Nothing to install | your resource, in its own file |
| `Database` | what is shared: players, money, vehicles. MariaDB, MySQL or PostgreSQL | every resource, a website, another machine |

`Sqlite` and `Database` have the same four functions, on the server, in a thread. The tables are yours to make, once, when your resource starts. After a restart of the whole machine, a base often starts later than the server: the first
calls wait for it, a minute at most after the start.

```lua
CreateThread(function()
    Database.execute('CREATE TABLE IF NOT EXISTS players (id VARCHAR(64) PRIMARY KEY, money INT NOT NULL)')
    Database.execute('CREATE TABLE IF NOT EXISTS cars (id INT AUTO_INCREMENT PRIMARY KEY, owner VARCHAR(64), model VARCHAR(64))')
end)
```

Then, for a player:

```lua
local id = GetPlayerIdentifierByType(source, 'macca')                                   -- the same on every visit; nil without a valid key
local player = Database.single('SELECT money FROM players WHERE id = ?', { id })        -- a row, or nil
if not player then                                                                      -- their first visit
    Database.execute('INSERT INTO players (id, money) VALUES (?, ?)', { id, 500 })
    player = { money = 500 }
end
local cars = Database.query('SELECT * FROM cars WHERE owner = ?', { id })               -- every row
local changed, newId = Database.execute('INSERT INTO cars (owner, model) VALUES (?, ?)', { id, 'akane' })   -- a car you give them
```

A car they buy takes the money and adds the car together. The server knows the price: never take it from the player.

```lua
local function buy(id, model, price)
    return Database.transaction({                                                       -- all of it, or none
        { 'UPDATE players SET money = money - ? WHERE id = ? AND money >= ?', { price, id, price }, changes = 1 },
        { 'INSERT INTO cars (owner, model) VALUES (?, ?)', { id, model } },
    })                                                                                  -- true: they have paid, and they have it
end
```

- Reading the money, then writing it back in two calls lets two purchases at once spend it twice. Let the query decide, as above:
  `changes = 1` undoes everything when the player could not pay. A step can also name its parts: `{ sql = 'UPDATE ...', values = { ... }, changes = 1 }`.
- A transaction holds within one database: what must go together lives in the same one.
- PostgreSQL gives the number of a new row only when the query asks for it: end the `INSERT` with `RETURNING id`, and `newId` is that value.
  The rest is written the same, `?` included; its JSON operator `?` is written `??`. A type Lua does not have (a list, a range) is asked for
  as text: `tags::text`. Dates with a time zone are read in universal time.
- A `BOOLEAN` column comes back as `true` or `false`. A computed answer (`name IS NOT NULL`) does too from PostgreSQL, but is `1` or `0` from MariaDB
  and MySQL, and `0` is true in Lua: compare it (`== 1`).
- `BEGIN`, `SET`, `USE` and `LOCK` are refused: the connections are shared.
- `AUTO_INCREMENT` is the word of MariaDB and MySQL. PostgreSQL writes `id SERIAL PRIMARY KEY`, SQLite `id INTEGER PRIMARY KEY`.
- A query over 200 ms is written in the console with its resource. An index on the column of the `WHERE` is the usual cure.
- Macca makes no table and knows nothing of your players: that is yours. So are the backups: stop the server before you copy a file of
  `data/sqlite/`.
- When a website changes the money of a connected player that your resource keeps in memory, your next save erases it. Let the website read,
  and ask the server to write.

**Setting up the database** (`Sqlite` needs nothing). MariaDB when in doubt; MySQL or PostgreSQL if you already have one. Install it with its
own installer on Windows, or `apt install mariadb-server` (or `postgresql`) on Debian and Ubuntu. Then, as its administrator, for MariaDB and
MySQL:

```sql
CREATE DATABASE macca;
CREATE USER macca@'127.0.0.1' IDENTIFIED BY 'a long password';
GRANT ALL ON macca.* TO macca@'127.0.0.1';
```

and for PostgreSQL:

```sql
CREATE USER macca PASSWORD 'a long password';
CREATE DATABASE macca OWNER macca;
```

Write its address in `data/secrets.cfg`, which resources cannot read, and restart the server:

```
set database_url "mysql://macca:a%20long%20password@127.0.0.1:3306/macca"
```

For PostgreSQL the address starts with `postgresql://`, and its port is 5432. In the password, write `@ : / # ? %` and the space as `%40 %3A %2F %23 %3F %25 %20`. On another machine, end the address with `?ssl=true`, or
`?ssl=unverified` with a certificate you made yourself. The `database` command of the server console says whether it answers, and if not, why. When the
database falls, scripts get an error at once, nobody is sent away, and the connection comes back by itself.

### Web requests

`PerformHttpRequest(url, handler, method, data, headers)` on the server talks to a website: a webhook, the API of your own
site. `handler(status, body, headers, error)` runs when the answer comes; `PerformHttpRequestAwait` gives it directly in a
thread. See [the page](../reference/functions/PerformHttpRequest.md) for its limits.

- Keep keys and webhook addresses in server files: a client script can be read by the players.
- Never build an address from what a player sends. `set http_localAddresses 0` refuses this machine and its local network,
  for a server whose resources do it anyway.

### Players

| Function | Side | What it does |
|---|---|---|
| `GetPlayers()` | server | the players' numbers, **as strings** |
| `GetNumPlayerIndices()`, `GetPlayerFromIndex(i)` | server | the older way |
| `GetPlayerName(player)` | both | their name (on the client, by the index that `GetActivePlayers()` gives) |
| `GetNumPlayerIdentifiers`, `GetPlayerIdentifier(player, i)`, `GetPlayerIdentifiers(player)`, `GetPlayerIdentifierByType(player, kind)` | server | who they are: `macca:<id>` first, proved by the key of their PC and the same on every server, then their address, `ip:<address>`. Keep the first one to know a player again: two players of one home share the same address |
| `GetPlayerEndpoint(player)` | server | their IP address, without the port, or nothing when they are not there |
| `GetPlayerLanguage(player)` | both | the language they chose in the launcher: `en`, `fr`, `zh-Hans`... On the client, without an argument: that of this player |
| `GetPlayerPing(player)` | server | Current QUIC round-trip estimate in milliseconds, rounded up to at least 1. Returns 0 for unknown players, local sessions and sessions waiting to resume. Reading it sends no probe. |
| `DoesPlayerExist(player)` | server | |
| `IsPlayerAceAllowed(player, right)` | server | whether the rights list allows `right` to the player, with no deny; `command.<name>` of an open command: yes, unless denied. It answers from `playerConnecting` on; an absent player: `false` |
| `IsPrincipalAceAllowed(principal, right)` | server | whether the rights list allows `right` to this principal (and those it inherits from), with no deny |
| `DropPlayer(player, reason)` | server | kicks the player: `playerDropped`, and their client stops its resources |
| `PlayerId()` | client | the player's local number (0) |
| `GetActivePlayers()` | client | the indexes of the players in your world: you (0), then the others, whose index is their number on the server |
| `NetworkIsPlayerActive(player)`, `NetworkGetPlayerIndexFromPed(ped)` | client | whether a player is in your world; which player a character belongs to (-1: nobody) |
| `GetPlayerServerId(player)`, `GetPlayerFromServerId(number)` | client | the number the server gave them, for any player in your world |
| `GetPlayerPed(player)` | client | the character of any player in your world, `0` otherwise; `-1` is you |

A player number can be written as a number or a string (`GetPlayerName('1')`).

#### Entities seen by the server

| Function | Side | What it does |
|---|---|---|
| `GetPlayerPed(player)` | server | the number of the player's character, from `playerJoining` on; `0` if unknown |
| `GetPlayerPoseSample(player)` | server | character position (`vector3`), capture time in session microseconds, ownership epoch, pose sequence and an alive flag, all from one world snapshot |
| `GetPlayerDriverSample(player)` | server | the driven vehicle's entity number, position (`vector3`), capture time in session microseconds, ownership epoch and pose sequence, all from one world snapshot |
| `DoesEntityExist(entity)` | server | whether the server knows this entity |
| `GetEntityCoords(entity)` | server | its last accepted position (`vector3`), from the synchronization |
| `GetEntityHeading(entity)` | server | its last accepted heading, in degrees |
| `NetworkGetEntityOwner(entity)` | server | the player who simulates it; `-1` for none |
| `GetEntityRotation(entity)` | server | the rotation of an object of the server; of the others, the heading only |
| `GetAllVehicles()`, `GetAllPeds()`, `GetAllObjects()` | server | the numbers of the vehicles and characters the players share, and of what the scripts created |
| `GetEntityScript(entity)`, `NetworkGetFirstEntityOwner(entity)` | server | the resource that created it, `nil` for the population; the player whose script created it |
| `GetEntityAttachedTo(entity)` | server | what carries this object, `0` for nothing |
| `GetEntityModel(entity)`, `GetEntityType(entity)` | server | its model, its kind |
| `GetVehiclePedIsUsing(ped)`, `GetPedInVehicleSeat(vehicle, seat)` | server | the vehicle of a character, the character in a seat |

All of it comes from the games of the players: good to check a position, not to prove one.

`GetPlayerDriverSample` returns `nil` for passengers, unknown players and pending changes of seat or
instance. After a transfer, the world waits for a pose from the current driver. A repeated query may
return the same sample. Treat the capture time as an estimate of the shared clock. Check the sequence,
elapsed time and distance between samples before interpolating a crossing. Start a new segment if the
vehicle or ownership epoch changes.

`GetPlayerPoseSample` reads the character even while driving. It returns `nil` until the server has
accepted a pose in the current instance and epoch. A stopped player may have an old sample.
Compare its time with `GetNetworkTime() * 1000` and choose a maximum age for your activity.
The alive flag follows the reported gait.

### json and msgpack

| Function | What it does |
|---|---|
| `json.encode(value[, options])` | the JSON text; options: `{ indent = true, sort_keys = true }` |
| `json.decode(text)` | the value; an unreadable text returns `nil` and the message, without an error |
| `msgpack.pack(...)` | the values one after the other, as bytes |
| `msgpack.unpack(bytes)` | all the values |

An empty table is written `[]`, a table with keys 1..n a list, others an object whose keys become strings; a vector
is written `{"x":...,"y":...,"z":...}`; `null` reads as `nil`. A table with holes (`{ [1] = 'a', [3] = 'c' }`) is
written as an object (`{"1":"a","3":"c"}`), never as a list with `null`.

### Vectors

`vector2(x, y)`, `vector3(x, y, z)`, `vector4(x, y, z, w)`, and their short names `vec2`, `vec3`, `vec4`, `vec(...)`.

- read with `v.x`, `v.y`, `v.z`, `v.w`, or in groups (`v.xy`, `v4.xyz`, `v.zyx`);
- `+`, `-`, `*`, `/` between two vectors of the same size or with a number, `-v`, `==`;
- `#v`: the length; the distance between two points: `#(a - b)` (or `vector.magnitude(a - b)`); `norm(v)`: the
  vector of length 1;
- `type(v)` returns `'vector'` for a `vector3`, `'table'` for a `vector2` or a `vector4`;
- a constructor accepts vectors (`vector3(v2, z)`, `vector3(v4)`) and a single number (all components);
- a vector cannot be changed (`v.x = 1` is an error);
- vectors cross events, exports, msgpack and the network, keeping their kind.

**`vector3` is Luau's native vector**: three 32-bit floats stored in the value itself, with no object created and no
work for the garbage collector; its operations run in machine code; it can be a table key by value; Luau's `vector`
library applies to it (`vector.dot`, `vector.cross`, `vector.normalize`...). `vector2` and `vector4`, less common,
are tables (`rawget` and `pairs` see them as such). There is no `quat` and no `glm` library.

### Hashes

`GetHashKey(name)` and `joaat(name)` return the **signed** 32-bit joaat hash, case-insensitive (`GetHashKey('adder')`
is negative). The backtick syntax works too: `` `adder` `` is replaced by its number before compiling.

### The model catalog

`GetModelCatalog(kind)` returns the game's models of one kind: `'vehicles'`, `'peds'` or `'weapons'` (for weapons,
`model` is their `weaponspec_...` definition, whose hash is used to give them). Each model is a table
`{ hash, model, label, category, family }`: `hash` is the signed hash, like `GetHashKey(model)`; `model` the technical name
(empty when unknown); `label` the name to show, in the language of the player (in English on the server, or in the one given:
`GetModelCatalog('weapons', 'fr')`), empty when the game has none; `category` and `family` two fixed words to sort with:
`'sedan'` in `'cars'`, `'sniper_rifles'` in `'rifles'`, `'gangs'` in `'people'`. `GetAllVehicleModels()` returns the vehicle
names.

### Loading a model (client)

A model is given by its hash (signed or not) or by its name:

- `IsModelValid(model)`, `IsModelInCdimage(model)`: does the game have this model;
- `RequestModel(model)`: asks for it to load and returns at once; the request goes on by itself. The model then stays loaded for your
  resource;
- `HasModelLoaded(model)`: true once the model is loaded (false if unknown or not there in time);
- `SetModelAsNoLongerNeeded(model)`: gives it back once your entity exists. Stopping the resource gives everything back. The game unloads a
  model when no resource holds it and no entity uses it;
- `IsModelAVehicle(model)`, `IsModelAPed(model)`: from the catalog.

```lua
local h = GetHashKey('216cstreamer')
RequestModel(h)
local limit = GetGameTimer() + 5000
while not HasModelLoaded(h) do
    if GetGameTimer() > limit then return print('Model not loaded in time') end
    Wait(0)
end
```

`CreateVehicle`, `CreatePed` and `CreateObject` load the model themselves: ask for it only to have it ready before.

### Creating a vehicle or a ped, changing ped (client)

**In a thread** (`CreateThread`): creation goes through a game task over several frames, and the call waits for its
result.

- `CreateVehicle(model, x, y, z, heading, network, mission)`: the heading in degrees; `network`: `true` to show it to every
  player ([below](#entities-for-every-player-client)), `false` for this player only; `mission` has no effect. Returns the
  vehicle's number, `0` on failure (the reason in the F8 console).
- `CreatePed(type, model, x, y, z, heading, network, scriptHost)`: the same; the ped type comes from the model (the
  first argument is read and ignored).
- A model of another kind is refused before reaching the game: a ped for `CreatePed`, a vehicle for
  `CreateVehicle`, from the catalog.
- `SetPlayerModel(player, model)`: the player becomes a new ped of this model, at the same place or in the same seat; the old ped
  is removed. Returns true if done. `PlayerPedId()` changes: read it again.
- `ChangePlayerPed(player, ped)`: the player takes control of this ped, at once. Returns true if done. The ped left behind stays in the
  world.

```lua
CreateThread(function()
    local me = PlayerPedId()
    local p, heading = GetEntityCoords(me), GetEntityHeading(me) -- in degrees
    local e = CreatePed(4, GetHashKey('a_m_x_aa_activewear_casual_mixed_mid_00'), p.x + 1.5, p.y, p.z, heading, false, false)
    if e ~= 0 and ChangePlayerPed(PlayerId(), e) then
        print('you are someone else')
    end
end)
```

- `GiveWeaponToPed(ped, weapon, ammo, hidden, equip, components)`: gives the weapon (the hash of its `weaponspec_...` definition,
  as `GetModelCatalog('weapons')` gives it, or that name); returns at once, the game gives it within a few frames, and
  gifts follow one another; a failure is shown on the console. `ammo` adds rounds, `equip` puts it in hand, `components` dresses
  it (see "Weapons and their pieces"). Hiding has no effect.

**Many at once.** A creation comes back a few frames later, about 80 ms. In a game mode, 112 objects took 8 seconds one after the other, and 2.5 asked from sixteen threads: a list, threads that
each take the next one, and a count of what is left.

```lua
-- In a thread. wanted: { { model, coords }, ... }; stillNeeded: false once the player has left. Gives the objects back in the same order.
local function createAll(wanted, stillNeeded)
    local made, taken, left = {}, 0, #wanted
    for _ = 1, math.min(16, #wanted) do
        CreateThread(function()
            while taken < #wanted do
                taken = taken + 1
                local i = taken
                local object = CreateObject(wanted[i][1], wanted[i][2])
                if object ~= 0 and not stillNeeded() then
                    DeleteEntity(object)
                    object = 0
                end
                made[i], left = object, left - 1
            end
        end)
    end
    while left > 0 do Wait(0) end
    return made
end
```

**A place that closes, then opens again before it is finished.** With a simple `open = true`, the first loop sees it come back to `true` and goes on beside the second one: 71 vehicles instead of 15, in one
of our game modes. Give each opening its own number:

```lua
local opening = 0

local function open(wanted)
    opening = opening + 1
    local mine = opening
    return createAll(wanted, function() return opening == mine end)
end

local function close() opening = opening + 1 end
```

**How many.** Everything scripts create shares the same places in the game, all resources together: [limits.md](limits.md) says how many, and what happens past them.

### Entities for every player (client)

**Many at once.** Each creation waits for its model, then for the game. One thread each, instead of one after the other, and everything is there in the time of the slowest: 23 cars and peds in 2 to 3 seconds instead of 5 to 8.

```lua
-- client: the whole scene at once, then go on
local scene = {
    { model = 'akane', coords = vector3(-2031.6, -5686.0, 3.0), heading = 90.0 },
    { model = 'cypher', coords = vector3(-2031.6, -5692.0, 3.0), heading = 90.0 },
}
CreateThread(function()
    local left = #scene
    for _, one in ipairs(scene) do
        CreateThread(function()
            one.car = CreateVehicle(one.model, one.coords, one.heading, true)
            left = left - 1
        end)
    end
    while left > 0 do Wait(0) end
    print('everyone is here')
end)
```

With `network` set to `true`, `CreatePed` and `CreateVehicle` show what they create to every player. The function waits for the
answer of the server, a few frames more, and the network ID is good as soon as it returns.

```lua
-- client: one enemy, seen by all
CreateThread(function()
    local at = GetEntityCoords(PlayerPedId()) + vector3(0.0, 10.0, 0.0)
    local enemy = CreatePed(4, 'a_m_x_aa_activewear_casual_mixed_mid_00', at, 180.0, true, true)
    if enemy ~= 0 then TriggerServerEvent('waves:born', NetworkGetNetworkIdFromEntity(enemy)) end
end)

-- client, on every player: each one gives orders to the enemies they simulate
CreateThread(function()
    while true do
        for _, ped in ipairs(GetGamePool('CPed')) do
            if GetEntityScript(ped) == GetCurrentResourceName() and NetworkHasControlOfEntity(ped) and not IsEntityDead(ped) then
                TaskCombatPed(ped, PlayerPedId())
            end
        end
        Wait(1000)
    end
end)
```

- **One game simulates it, the others see a copy.** At first, the game of the player who created it. When they leave or walk
  away, the nearest player takes over: the entity does not come back to life, it goes on from where it is.
- **Give your orders where it is simulated**: `NetworkHasControlOfEntity(entity)`. `NetworkRequestControlOfEntity(entity)` asks for
  it, `NetworkGetEntityOwner(entity)` tells who has it. An order given to a copy does nothing that lasts.
- **What travels**: the place, the gait, the seat, the weapon, the aim and the shots, a fall, the death, the look and the damage of a vehicle, whether it is
  frozen in place or hidden. And
  what your script puts on a character, whenever it does: its clothes and its hair (`SetPedClothes`), its opacity (`SetEntityAlpha`,
  `SetEntityVisible`), its wetness and its sweat, the animations it plays (`PlayEntityScriptedAnim`), its way of moving
  (`SetPedDesiredLocoMotionType`), its fastest pace (`SetPedMaxMoveBlendRatio`), and whether it is frozen in place (`FreezeEntityPosition`), even in
  the air. A player who arrives later sees it as it is, and the one who
  takes it over keeps it so.
- **What does not**: the tasks and the settings (relationship group, accuracy, `SetBlockingOfNonTemporaryEvents`...). A character taken over stands
  still: that is why the loop above runs on every player. Keep what it must remember in `Entity(entity).state`.
- Hits work both ways: a player hurts it wherever it is simulated, and it hurts the player it strikes.
- **At most 50 per player** at a time (`sync_maxScriptEntities`). Beyond that, the function returns `0` and the console says why.
- It leaves for everyone when you delete it, or when the resource that created it stops on the player who simulates it.
- `NetworkRegisterEntityAsNetworked(entity)` shares one you created for yourself first.

The server keeps the last word:

```lua
-- server
AddEventHandler('entityCreating', function(entity)              -- no one sees it yet
    if GetEntityScript(entity) ~= 'waves' then CancelEvent() end -- it leaves the game of its creator too
end)
AddEventHandler('entityCreated', function(entity) SetEntityOrphanMode(entity, 1) end) -- it leaves with its creator
AddEventHandler('entityRemoved', function(entity) print('gone', entity) end)
```

- `sv_entityLockdown strict`: the scripts of the players create nothing for all, only the server does.
  `SetRoutingBucketEntityLockdownMode(bucket, mode)` decides for one instance.
- `SetEntityOrphanMode(entity, mode)`: what becomes of it when no one is left to simulate it. `0`, the default: it stays as long as
  its creator is connected or someone sees it. `1`: it leaves with its creator. `2`: it always stays.
- None of this touches the traffic, the passers-by, the players' cars or what they hold.

**Objects** work the same way, with a simpler rule: an object is not simulated, a game holds it. `CreateObject(model, x, y, z, true)` shows it to every
player, and what your script does with it there is shown to the others.

```lua
-- client: a crate that every player sees in my hands, then on my truck
CreateThread(function()
    local crate = CreateObject('prop_am_roadcone_01a', GetEntityCoords(PlayerPedId()), true, true, false)
    AttachEntityToEntity(crate, PlayerPedId(), GetEntityBoneIndexByName(PlayerPedId(), 'SKEL_R_Hand'), vector3(0.1, 0.0, 0.0), vector3(0.0, 0.0, 0.0),
        false, true, false, false, 2)
    Wait(5000)
    AttachEntityToEntity(crate, truck, 0, vector3(0.0, -1.5, 1.0), vector3(0.0, 0.0, 0.0), false, true, false, false, 2)
end)
```

- **What travels**: its place, its rotation, `SetEntityVisible`, `SetEntityAlpha`, and what it is attached to: a player, a character, a vehicle or another
  object that the players share. Attached to an entity that only this game has, it is shown where it is.
- Its place is read 10 times a second, and the others see it slide from one to the next. It does not fall or roll on its own in their games: they bump into it,
  they do not push it.
- `NetworkRequestControlOfEntity` passes it to another player, even from the hands of the first: a script that takes an object from someone starts there. It comes
  frozen: `FreezeEntityPosition(object, false)` lets it move again.
- What a player carries on them leaves with them, unless `SetEntityOrphanMode(object, 2)`. An object left on the ground stays, as the mode says.
- On the server, `GetEntityCoords(object)` follows what carries it and `GetEntityAttachedTo(object)` tells who that is.
- An object that belongs to no player (a barrier, a crate of the map) is better created [on the server](#objects-of-the-server): it costs nothing while it does
  not change.

### Clothes, haircuts and beards (client)

Jason and Lucia wear pieces, one per slot of the body (`hair`, `beard`, `hats`, `tShirts`, `shoes`...). A new piece takes the place of the one in its slot.

- `GetClothesSlots()`: the names of the slots;
- `GetClothesCatalog(slot)`: the pieces of the game for one slot, each `{ model, color, gender, state, kits, names }`, with one kit per colour, pattern or
  level. Both also answer on the server, for a shop that checks what it sells;
- `GetPedClothes(ped)`: the clothes a ped wears; `GetPedBodyParts(ped)`: its hair, beard, face and skin. Each piece is `{ kit, state, slot, name }`;
- `SetPedClothes(ped, pieces)`: puts pieces on a ped, each by its name or as `{ kit, state }`. It returns at once: the game does it over a few frames;
- `GetModelOutfits(model)`: the whole outfits a passer-by or an animal can wear, to give to `SetPedOutfit(ped, outfit)`: a uniform, a crowd where no two
  people look the same.

```lua
SetPedClothes(PlayerPedId(), { 'tie_front_shrug_black_crochet', 'hair_color_jet_black' })
```

About 5,300 pieces have a name: the piece, then its colour, in English, small letters and `_`. The same name is good for a man and a woman when the game has
both: the version made for the ped is taken. A name never moves to another piece: it can be kept in a database.

```lua
-- Another haircut for Lucia
for _, piece in ipairs(GetClothesCatalog('hair')) do
    if piece.model:find('hairbob') and piece.gender == 'female' then
        SetPedClothes(PlayerPedId(), { { piece.kits[1], piece.state } })
        break
    end
end
```

The colour of the hair comes with the haircut: the same `model` has one entry per `color` (`blonde`, `brunette`, `dyed`...). Everything else works the same
way: a lipstick (`makeupLipstick`), a tattoo (`tattooBackFull`, `tattooArmSleeveLt`...: left is `Lt`, right is `Rt`), a build (`bodyShapeWeight`: 21 kits from the thinnest to the
heaviest, the 11th is the usual one; `bodyShapeMuscle`: 11 kits).

A helmet on a motorbike goes on by itself, with the gesture: `RequestPedHelmetFromKit(ped, true, kit, false)`, with a kit of `GetClothesCatalog('helmets')`, or 0 for
the usual one. `RequestPedHelmetRemoval(ped)` takes it off.

**A ped takes 22 added pieces**, on top of the ones it was made with: a limit of the game. A piece that takes the place of an added one costs nothing, and
`RemoveOutfitKitFromPed` gives a place back. `SetPedClothes` leaves out what the ped already wears and puts the most visible first (clothes, hair, large
tattoos, then nails and rings); the console names what found no place. `SetPedOutfit(ped)` puts a ped you created back in its first outfit, with its 22 places free.
The other players see you with the same limit.

Keep what a player chose, by its names or as `{ kit, state }` (in a KVP or on the server), and give it back when the player comes in: it survives a
death, not a departure. A piece only fits the body it was made for.

### Weapons and their pieces (client)

A weapon of the game is made of pieces: barrel, magazine, sight, grip, stock, finish. Give them with the weapon, and it keeps them.

```lua
-- client: the pistol of a gang of the game, with 60 rounds, in hand
local pieces = GetWeaponPresetComponents('weaponpreset_pistol_polymer_ambient_cashcity_01')
GiveWeaponToPed(PlayerPedId(), 'weaponspec_pistol_polymer_default', 60, false, true, pieces)
```

- **Piece by piece**: `GetWeaponComponents(weapon)` lists what goes on a weapon, with the slot of each piece, its name to show, and which one the weapon comes with. A piece you give takes the place of the original one of its
  slot, and the other slots keep theirs: `GiveWeaponToPed(ped, weapon, 60, false, true, { 'weaponmod_pistol_service_muzzle_suppressor_01' })` is the same pistol with a silencer.
- **What a piece needs**: some only show with another one, listed in `needs`. A flashlight or a foregrip wants a handguard with rails: give both.
- **Paint**: `GetWeaponFinishZones(weapon)` lists what can be painted (the main metal, the grip, the wood, the camouflage...), and `GetWeaponFinishes(weapon, zone)` the colours, metals, woods and camouflages of a zone, with a
  label and a colour to draw. Each has a `hash`: a piece like another, given with the weapon. One paints one zone, so give one per zone to paint all of it.
  In one zone, a metal and a colour go together and the game blends them: gold and red make a shiny red. Of two colours, two metals or two woods, the last one given stays, and F8 says the other was left out.

```lua
-- client: a rifle with a camouflage, and its main metal in the first metal of the list
local rifle, looks = 'weaponspec_autorifle_carbine_default', { 'weapondeco_pattern_ss72_004_02' }
for _, finish in ipairs(GetWeaponFinishes(rifle, 'metalprimary')) do
    if finish.kind == 'metal' then
        looks[#looks + 1] = finish.hash
        break
    end
end
GiveWeaponToPed(PlayerPedId(), rifle, 60, false, true, looks)
```

- **The presets**: the game has 181 weapons dressed for its characters, its gangs, its missions and its shops, in
  [weapon-presets.md](../reference/weapon-presets.md). `GetWeaponPresetComponents` gives the pieces of one. It is a whole weapon, frame included: nothing is added to such a list.
- **To change the look of a weapon the ped has**, give it again with other pieces: the new one takes its place, and the rounds stay.
- **On the weapon in hand**, for a preview at a workbench: `RemoveWeaponComponentsFromWeaponObject` takes the old pieces off, then, on the same
  frame, `GiveWeaponComponentsToWeaponObject(GetCurrentPedWeaponEntityIndex(ped, 0), pieces)` puts the new ones. Put away and drawn again, the
  weapon has the pieces it was given with.
- **A whole look** is one piece on its own: 130 of them, on the slot `whole` of `GetWeaponComponents`, such as `weaponkit_sniper_country_ie_ha_01`, "Hunter's Laird 350". Give it alone; the game unfolds it, and the weapon then lists other
  pieces than the one asked for. Some presets are made this way.
- `GetWeaponObjectComponentHashes` lists what the weapon in hand has now.
- `GetWeaponObjectFromPed` is not a way to read it: the ped drops the weapon.
- The other players see the pieces, and the change.
- **In the world, without a ped**: `CreateWeaponObject(weapon, coords, pieces)` lays a weapon down, built the same way: a wall of weapons, a shop, a prize. Each client creates its own, and nobody picks it up:
  your script gives the weapon.
- **A player arrives with bare hands**: your resources give what your mode needs.
- **What a ped can carry**: one one-handed weapon and two long ones. Another one-handed weapon takes the place of the first, without an error.
- **To take a weapon back**: `RemoveWeaponFromPed(ped, weapon)`, or `RemoveAllPedWeapons(ped)`. They also take the weapons the game itself gave the
  ped, such as the gun of a guard: `RemoveWeaponFromPedByGuid` cannot, those belong to them.

### Death, and coming back (client)

When a player dies, the game shows its red screen, fades to black after 6 seconds, then puts them back on their feet somewhere near. To decide yourself,
act before that. Here the player stays on the ground until someone helps them:

```lua
AddEventHandler('EVENT_ENTITY_DESTROYED', function(data)
    local me = PlayerPedId()
    if data.victim ~= me then return end
    ResurrectPed(me)                -- alive again: the game no longer takes them away
    TaskKnockedOut(me, -1, false)   -- on the ground, and the keys do nothing
    Wait(300)
    SetEntityHealth(me, GetEntityMaxHealth(me))
    TriggerServerEvent('hospital:server:down', data.cause)
end)

RegisterNetEvent('hospital:client:help', function()
    TaskKnockedOutSetDuration(PlayerPedId(), 0) -- they get up
end)
```

- `data.source` is the entity that did it, 0 if there is none, and `data.cause` what did it (a weapon), 0 when the game does not say.
- To come back elsewhere: `ResurrectPed`, then `SetEntityCoords`.
- The other players see them fall, lie and get up. `WasPedKnockedOut` only answers for your own ped: tell the others with a state bag.
- The server decides who may help: check the distance there, and never trust an event that says "I am healed".

### Finding the objects of the decor (client)

`GetGamePool` lists the peds and the vehicles. The objects are thousands: they are looked for around a place, in a set.

```lua
-- client
local function objectsNear(at, radius)
    local set, found = CreateItemSet(true), {}
    GetEntitiesNearPoint(at, radius, set, 3) -- 1: peds, 2: vehicles, 3: objects
    for i = 0, GetItemSetSize(set) - 1 do
        found[#found + 1] = GetObjectFromIndexedItem(GetIndexedItemInItemSet(i, set))
    end
    DestroyItemSet(set)
    return found
end
```

- 256 at most in one search, among what the game has loaded around the player. Once a second is enough for a script that watches what is around.
- **An object keeps its number** as long as it is there: keep it, compare it, find it again. When the player goes away, the game removes the object, and
  `DoesEntityExist` returns false; when they come back, it is another object.
- Destroy the set once it is read. The sets a resource leaves are given back when it stops.
- **Is there one here?** `DoesObjectOfTypeExistAtCoords(at, radius, model, false)` answers for one model, the objects of the map included.
- **The nearest object of a model**, a cash machine for instance: search around the player and keep the model you want. `GetClosestObjectOfType` does not see
  what the map placed, only the objects created since.

```lua
-- client
local function nearest(models, radius)
    local at, best, distance = GetEntityCoords(PlayerPedId()), 0, radius
    for _, object in ipairs(objectsNear(at, radius)) do
        local far = #(GetEntityCoords(object) - at)
        if models[GetEntityModel(object)] and far < distance then best, distance = object, far end
    end
    return best, distance
end
local machine = nearest({ [GetHashKey('prop_am_atm_03a')] = true, [GetHashKey('prop_am_atm_lombank_01a')] = true }, 3.0)
```

### A ped far away, or a parked car, is only a sketch (client)

The game takes parts of the body away from a ped nobody sees closely, and gives them back when the player comes near: 34 parts beside the player, about 20 at thirty metres, a dozen past forty, and five for
a spectator of a crowd. So a script cannot do everything with it:

- an order (`TaskGoStraightToCoord`, `TaskCombatPed`...) does nothing: give it again when the ped is closer;
- 64 natives that would read a missing part are left out, and the F8 console says it, for example `GetPedMoney`, `GetPedBoneCoords`, `SetPedMoney` or `TaskStartScenarioInPlaceHash`;
- its place, its model, its visibility, freezing and deleting it work as usual.

Ask what you need within about 25 metres of the player, and let the client of the nearest player do it when the others are far.

Another player, or a ped of another player, that is **behind the camera** moves in steps: the game places it about one frame in five as long as nobody can see it. `GetEntityCoords` is then a few frames late. For a
shot in the back or a sound of steps, ask the client that owns it, or the server.

A parked car nobody uses is a sketch too, even a few metres away: 7 to 12 parts, where a car on the road has about 20. Five natives are left out on it, and the F8 console says it:
`ForceEntityAiAndAnimationUpdate`, `GetVehicleSteerBias`, `SetCanAdjustGroundClearance`, `SetVehicleHandbrake`, `SetVehicleSteerBias`.

### Removing an entity, and the density of the streets (client)

- `DeleteEntity(entity)`: removes a vehicle, a ped or an object, whoever created it, within a frame or two; never your own ped.
- A shared vehicle then goes for everyone if your player drives it, was the last to drive it (a garage that takes them out, then stores the car), or if one of their scripts created it and
  nobody drives it. Any other one comes back after a second: remove it from a server script.
- The same goes for its place: move a parked vehicle from a server script. Moved by a client script, it goes back where it was; by less than three metres, it counts as a shove, and it stays there for
  everyone ([sync_pushVehicles](../reference/convars/sync_pushVehicles.md)).

The density natives (`SetPedDensityMultiplierThisFrame`, `SetVehicleDensityMultiplierThisFrame`, `SetRandomVehicleDensityMultiplierThisFrame`,
`SetParkedVehicleDensityMultiplierThisFrame`) are to be called every frame (`Wait(0)`).

### Stored values (KVP)

A resource keeps values from one session to the next, its own and per side (client, server):
`SetResourceKvp(key, text)`, `SetResourceKvpInt(key, integer)`, `SetResourceKvpFloat(key, float)` (and their
`NoSync` variants), `GetResourceKvpString(key)` (`nil` if absent), `GetResourceKvpInt(key)` and
`GetResourceKvpFloat(key)` (0 if absent), `DeleteResourceKvp(key)`, and the prefix search:
`local h = StartFindKvp('favorite:')`, then `FindKvp(h)` until `nil`, then `EndFindKvp(h)`. A value keeps its kind:
`GetResourceKvpString` on an integer returns `nil`. Storage: on the player's PC, per server,
`%LOCALAPPDATA%\macca\servers\<server key>\kvp\client\<resource>.json`; on the server,
`data\kvp\server\<resource>.json`.

Writes run in the background. `FlushResourceKvp()` waits for pending changes, retries a failed write
and raises an error if it fails. On the server, `GetResourceKvpStatus()` reads the whole resource's
storage status without waiting for the writer. The first access loads the file.

| Status | Meaning |
|---|---|
| `saved` | All changes are saved, or the resource has no values yet. |
| `pending` | A change or retry is queued or being written. |
| `failed` | A write failed. Setting the same value again requests a retry. |
| `unreadable` | The file could not be read in full. Check it before changing any value. |
| `memory` | This host has no storage folder. Values last for this session only. |

Reading a damaged file leaves it in place. On an explicit change, Macca first saves a copy with
an `.illisible-...` suffix. If that copy fails, the change fails. A successful write covers one resource's
file. It cannot commit an external payment or a change to another resource in the same operation.

### Promises

| Syntax | What it does |
|---|---|
| `promise.new()`, `promise.new(function(p) ... end)` | a pending promise; the function receives it (an error inside rejects it) |
| `p:resolve(value)`, `p:reject(reason)` | resolves it, rejects it (once: later calls have no effect) |
| `p:next(on_resolved, on_rejected)` | returns a **new** promise, resolved with what the function returns; an error in the function rejects it; `on_rejected` catches a reason |
| `promise.all(list)` | resolved with the list of values when all are settled; rejected if one is |
| `promise.first(list)` | settled like the first one that is |
| `promise.map(list, f)` | `f(item)` returns a promise; items go one after the other |
| `Macca.Await(p)` | in a thread: waits for the promise, returns its value or raises its reason |

The functions given to `next` run at once, when the promise settles. A promise resolved with another promise waits
for it, and so does a promise returned by a `next` function. `p.state` is 0 pending, 3 resolved, 4 rejected, and
`p.value` holds the value or the reason. `Macca.Await` also waits for a promise that waits for another.

### Lua itself

**Luau**, compiled to machine code, in a sandbox:

- available: `coroutine`, `table`, `string` (with `pack` and `unpack`), `utf8`, `math`, `bit32`, `buffer`, `vector`,
  and from `os`: `time`, `clock`, `date`, `difftime`; these libraries are frozen (a script cannot change them);
- `load` only takes text; `debug.traceback` and `debug.getinfo` exist, the rest of `debug` does not;
  `collectgarbage` only counts (`collectgarbage('count')`): memory cleanup is the layer's job;
- missing: `io`, `package`, `loadstring`, `getfenv`, `setfenv`, `dofile`, `loadfile`, `os.execute`,
  `os.exit`, `os.getenv`, `os.remove`, `os.rename`.

What Luau changes:

- **one number type**, a 64-bit float: integers are exact up to 2^53; `7.0` and `7` are the same number, which travels
  as an integer in events, JSON and msgpack; `math.type` (added by the layer) says `'integer'` for a whole number,
  `'float'` otherwise;
- added: `+=`, `-=`, `..=`..., `continue`, `if ... then ... else ...` in an expression, optional types
  (`local n: number = 0`);
- missing: `?.`, `goto`, the bitwise operators of Lua 5.3 (`&`, `|`, `<<`...: use `bit32`), `<close>`, `__gc` on a
  table;
- **backticks** mean a hash (`` `adder` `` is the hash of `adder`, replaced before compiling): Luau's interpolated
  strings, which use them too, are therefore not available;
- error messages are Luau's ("attempt to index nil with 'field'").

## 10. Game natives

Only the natives that have been checked can be called. A native that the previous game also had keeps its name; the others have a name that says what
they do. Their arguments are not always the ones you know: read the page.

- Each native is a **global function named after it**: `PlayerPedId()`, `GetEntityCoords(ped)`,
  `SetVehicleDensityMultiplierThisFrame(0.1)`. The function is built on first use.
- **They run on the client**, in the game's tick. The server also has those that make sense there: to [read an entity](#what-the-server-knows-of-an-entity)
  and to [act on it](#natives-called-by-the-server). Any other native called on the server is a Lua error that says so.
- A native that is not available does not exist: calling it gives Lua's ordinary error ("attempt to call a nil value
  (global 'Name')").
- For now a native or a function of this API may be **renamed** from one version to the next, without a detour: the release notes say it.
- An integer of 64 bits can also be given as text (`'0xE527E53C6FD1A159'`): a number only keeps 53 bits exactly.

What scripts give and receive. Every type, one by one: [types.md](../reference/types.md).

| Kind | From Lua | To Lua |
|---|---|---|
| integer, unsigned, 64-bit integer | an integer (a whole float, a boolean) | an integer; a 64-bit one too large to stay exact, as text (`'0x...'`) |
| float | a number | a float |
| bool | a boolean (or 0 / 1) | a boolean |
| hash | a name (hashed with joaat) or a number | a signed integer |
| model | a name or a hash | its hash: `GetEntityModel(car) == GetHashKey('akane')` |
| 64-bit hash | a name, or its number as a text (`'0x...'`) | a text |
| entity | an entity number | an entity number |
| vector | a `vector3`, **or three numbers in a row** | a `vector3` |
| string | a string | a string |
| list | a list of names or hashes | a list |
| settings | a table ([below](#settings-given-in-a-table)), or a string of at most N bytes (`string.pack`) | a string of N bytes |

- An **entity** is an opaque integer: it can be compared and used as a table key; `0` means "no entity". It is only
  valid on this PC and for this session.
- A missing argument is zero, or the native's default. An argument of the wrong kind is a Lua error at the script's
  line.
- A number that is not finite, or a point more than 50 km away, is an error too: the map is 24 km wide, and the game stops at once when it
  receives such a point.
- Some natives need one of the game's own script machines to be running: those calls are refused.
- **Angles are in degrees** since Macca 0.4.8: a heading, a rotation, a camera, a tolerance. A heading goes from 0 to
  360, 0 is north and 90 west. The game itself counts in radians; Macca converts, on both sides (the list of what it converts:
  [natives/angles.tsv](../../natives/angles.tsv)). A field of view was already in degrees. The raw blocks you pack yourself
  (`string.pack`) go to the game as they are: an angle inside one stays in radians.
- `GetVehicleEngineHealth` returns a share between 0 and 1.

### The names of the game

Many natives take a name of the game. These lists come from its files, each name with what it is:

| For | The list | Used by |
|---|---|---|
| vehicles, characters, animals, weapons | [vehicles.md](../reference/vehicles.md), [characters.md](../reference/characters.md), [weapons.md](../reference/weapons.md) | `CreateVehicle`, `CreatePed`, `GiveWeaponToPed` |
| the world: layers, places that change, doors | [map-layers.md](../reference/map-layers.md), [world-states.md](../reference/world-states.md), [doors.md](../reference/doors.md) | `RequestIpl`, `RequestWorldState`, `GetDoorIdFromHash` |
| sparks, smoke, fire, water | [particle-effects.md](../reference/particle-effects.md) | `StartParticleFxLoopedAtCoord` and the like |
| what a character can be set to do | [scenarios.md](../reference/scenarios.md) | `TaskStartScenarioInPlaceHash` |
| ways of walking and running | [walk-styles.md](../reference/walk-styles.md) | `SetPedDesiredLocoMotionType` |
| how a character fights | [combat-profiles.md](../reference/combat-profiles.md) | `SetPedCombatInfo` |
| its mood, its personality, how it shoots, the crimes, the looks of a point on the map | [values.md](../reference/values.md) | `SetPedPersonality`, `SetPedFiringPattern`, `SuppressCrimeThisFrame`, `BlipAddForStyle`... |
| what a number means: settings of a character, fighting, driving, doors | [numbers.md](../reference/numbers.md) | `SetPedConfigFlag`, `SetPedCombatAttributes`, `TaskVehicleDriveWander` |
| where to put an object: a hand, a back, a bonnet | [bones.md](../reference/bones.md) | `GetEntityBoneIndexByName` |
| the weather | [weather.md](../reference/weather.md) | `SetWeatherType` |
| what a player picks up | [pickups.md](../reference/pickups.md) | `CreatePickup` |
| music | [music.md](../reference/music.md) | `TriggerMusicEventWithHash` |
| movies: adverts, television, arcade games | [movies.md](../reference/movies.md) | `SetBinkMovie`, `DrawRectRt` |
| interiors, and what goes in them | [interiors.md](../reference/interiors.md), [interior-sets.md](../reference/interior-sets.md) | `GetInteriorAtCoords`, `ActivateInteriorEntitySet` |
| what the ground is made of | [materials.md](../reference/materials.md) | `GetShapeTestResultIncludingMaterial` |
| the colours of the interface | [interface-colours.md](../reference/interface-colours.md) | `GetColorFromName` |
| who is whose enemy | [relationship-groups.md](../reference/relationship-groups.md) | `SetPedRelationshipGroupHash` |
| weapons, and what characters carry | [weapon-presets.md](../reference/weapon-presets.md), [weapon-loadouts.md](../reference/weapon-loadouts.md) | `GiveWeaponToPed`, `GiveWeaponCollectionToPed` |
| the icons of the map, the pictures | [map-icons.md](../reference/map-icons.md), [pictures.md](../reference/pictures.md) | `SetBlipSprite`, `DrawSpriteUv` |
| the sounds of the menus and the phone | [interface-sounds.md](../reference/interface-sounds.md) | `CreateSound` |
| explosions, shakes of the camera, filters | [explosions.md](../reference/explosions.md), [camera-shakes.md](../reference/camera-shakes.md), [screen-filters.md](../reference/screen-filters.md) | `AddExplosion`, `ShakeGameplayCam`, `SetTimecycleModifier` |
| the parts of a vehicle, the radios, the controls | [vehicle-parts.md](../reference/vehicle-parts.md), [radio-stations.md](../reference/radio-stations.md), [controls.md](../reference/controls.md) | `GetVehicleModsByCategory`, the radio, `IsControlPressed` |

A script can also ask for some of them while the game runs: `GetModelCatalog` (vehicles, characters, weapons), `GetModelOutfits`, `GetClothesCatalog`, `GetPlaceCatalog`. `GetParkingSpots` gives the places where
the game parks its vehicles around a point, with their heading: where a car comes out of a garage.

### Doors

The game has 3,570 doors: banks, police stations, houses, garages, barriers. One line on the server locks one for every player, those who join later too.

```lua
-- server
SetDoorLocked(0x0001776E, true)  -- the vault of the bank of Ocean Beach
SetDoorOpen(0x0001776E, 0.5)     -- half open; 0.0 closes it without locking it
SetDoorLocked(0x0001776E, nil)   -- back to the game, as it was
```

- [doors.md](../reference/doors.md) has them all; `GetDoors(coords, radius)` gives those around a point, on both sides.
- The two leaves of an entrance go together. `true` as a third argument sets one leaf alone.
- A resource that stops gives its doors back.
- The same functions on a client are for that player only: a mission, a house only that player can enter. They go before what the server says.
- Each game sets the doors within 120 metres of its player. The game keeps a fixed number of places for doors, so do not ask it for the whole map with `GetDoorIdFromHash`.
- To follow a change: `AddStateBagChangeHandler(nil, 'doors', function(_, door, locked) ... end)`. `door` is the hash in 8 hexadecimal digits.

### Scenery that comes and goes

The game keeps 1,587 pieces of scenery aside, and 715 places that change all at once: a stage on a roof, a building site, a burnt house, a cargo ship at sea. The game of each player holds its own, so a
client asks for them; a value of the global state shows them to everyone, those who join later too.

```lua
-- server: "stage on", "stage off"
RegisterCommand('stage', function(_, args)
    GlobalState.stage = args[1] == 'on'
end, true)

-- client: the stage on the roof of the Neo Paloma, in Tequesta
local STAGE = 'stunt_promoter_launch_party_stage_built'
local function show(on)
    if on then RequestIpl(STAGE) else RemoveIpl(STAGE) end
end
show(GlobalState.stage)
AddStateBagChangeHandler('stage', 'global', function(_, _, on) show(on) end)
AddEventHandler('onResourceStop', function(name)
    if name == GetCurrentResourceName() then show(false) end
end)
```

- One piece is a **layer**: [map-layers.md](../reference/map-layers.md) has them all, with what each one puts in place and where. `IsIplActive` answers at once; the scenery itself comes and goes in two or three seconds, with
  its collision.
- A layer is a switch, not a counter: asked for by two resources and removed by one, it is gone for both. Many are already there when the game starts: leave those alone, or give them back.
- A whole place is a **state of the world**: [world-states.md](../reference/world-states.md). The ship of Leonida Bay is some fifty layers, and one line brings them all:

```lua
-- client: afloat; 'position2', it lists; 'position3', it has sunk
RequestWorldState('my-resource', 0x2B41AC1B, 'position1', 2, true, false, 0.0, 0)
-- later: the open sea again
ReleaseWorldState('my-resource', 0x2B41AC1B, true)
```

- Some doors come with a layer: `GetDoors` gives its name in `layer`.

### Pictures of the game (client)

A script can draw the pictures of the game, and the icons of its map, without a page. Load the dictionary, then draw on every frame:

```lua
-- client: the car of the map, in the middle of the screen
CreateThread(function()
    RequestStreamedTxd('blips')
    while not HasStreamedTxdLoaded('blips') do Wait(0) end
    local height = 0.1 -- a tenth of the height of the screen
    while true do
        DrawSpriteUv('blips', 'blip_car', 0.5, 0.5, height / GetAspectRatio(), height, 0.0, 255, 255, 255, 255, 0.0, 0.0, 1.0, 1.0)
        Wait(0)
    end
end)
```

- The place is the centre of the picture, from 0 to 1. A square picture needs its width divided by `GetAspectRatio()`.
- The colour multiplies the one of the picture: the icons of the map are white, so they take yours.
- For more than a few pictures, a [page](#11-web-interface-nui) is easier.

### A portrait of a character

The game takes studio pictures of its own characters: head and shoulders, in the clothes they wear, on a transparent background. [`CreatePedPortrait`](../reference/functions/CreatePedPortrait.md) asks for one,
in two to three seconds; [`DrawPedPortrait`](../reference/functions/DrawPedPortrait.md) shows it: an identity card, a player list, a phone contact.

In a web page, leave a transparent square and draw the portrait behind it. The page says where its square is:

```js
// in the page, once the card is open
const box = document.querySelector('#portrait').getBoundingClientRect();
fetch(`https://${GetParentResourceName()}/frame`, { method: 'POST', body: JSON.stringify({
  x: box.x / innerWidth, y: box.y / innerHeight, width: box.width / innerWidth, height: box.height / innerHeight,
}) });
```

```lua
-- client.lua
local frame
RegisterNUICallback('frame', function(data, answer) frame = data answer({}) end)

function ShowCard(ped)
    CreateThread(function()
        local portrait = CreatePedPortrait(ped)
        while portrait ~= 0 and frame do
            DrawPedPortrait(portrait, frame.x + frame.width / 2, frame.y + frame.height / 2, frame.width, frame.height)
            Wait(0)
        end
        DeletePedPortrait(portrait) -- the card is closed: frame = nil
    end)
end
```

Four portraits at once, all resources together, one made at a time: for a long list, make those that show and give back the others.

### Settings given in a table

Some natives read a whole group of settings: an animation, a sound, a destination. Give them a table, with only what you need; the page of the native lists its fields and what each is worth
without it.

```lua
PlayEntityScriptedAnim(ped, { dict = dict, clip = 'j_greet_nod_001', filter = 'upperbody_filter', overlay = true }) -- a nod, while walking
PlaySound(sound, { entity = vehicle })                                                                     -- from the car, and it follows it
TaskGoStraightToCoord(ped, { position = vector3(120.0, -40.0, 8.0), speed = 2.0, heading = 90.0 })
```

A missing or unknown field raises an error that names it. Angles are in degrees, as everywhere. The bytes some scripts build with `string.pack` still work.

### Voices and their subtitles

A conversation of the game plays with its subtitle, in the language of the player, at the level of the game's dialogues. Nobody has to be there: a place can speak.

```lua
-- client
local function say(name, role, at)
    local talk = GetHashKey(name)
    if not CreateNewScriptedConversation(talk) then return false end
    PreloadScriptConversation(talk)
    SetPositionForNullConvPed(talk, role, at)
    local limit = GetGameTimer() + 6000
    while not IsScriptedConversationLoaded(talk) do
        if GetGameTimer() > limit then return false end
        Wait(0)
    end
    StartScriptConversation(talk)
    return true
end
say('AG_SUR_GEN_CHATTER_2E', 0xFB54A1B0, GetEntityCoords(PlayerPedId())) -- a line of the arcade game Survivor
```

- `role` is who speaks in the data of the game. [AddPedToConversation](../reference/natives/AUDIO/AddPedToConversation.md) gives it to a character, whose lips move;
  [SetEntityForNullConvPed](../reference/natives/AUDIO/SetEntityForNullConvPed.md) gives it to a vehicle or an object.
- It is ready in about half a second. `IsScriptedConversationPlaying` tells when it is over, `StopScriptedConversation(talk)` cuts it at once. The player being hit can cut it too.
- A conversation with several lines says one each time, never the same twice; once they are all said, it stays silent, until
  [ClearConversationHistoryForScriptedConversation](../reference/natives/AUDIO/ClearConversationHistoryForScriptedConversation.md)`(talk)`.
- The subtitle is part of the HUD: element 27 (`FEED_SUBTITLES`) must stay visible.
- **One line alone**, with no subtitle: [PlayPedAmbientSpeechNative](../reference/natives/AUDIO/PlayPedAmbientSpeechNative.md) for a character,
  [PlayAmbientSpeechFromPositionNative](../reference/natives/AUDIO/PlayAmbientSpeechFromPositionNative.md) for a place, [PlayAmbientSpeechOnEntity](../reference/natives/AUDIO/PlayAmbientSpeechOnEntity.md)
  for an object. With `profile = 'SPEECH_PARAMS_FORCE_FRONTEND'` it is heard everywhere, like a radio. The game refuses a line of the same group said again too soon.
- [GetLabelText](../reference/compat/GetLabelText.md) reads a subtitle, or any text of the game, to show it yourself.

### Voice chat

Macca carries the voices of the players itself: nothing to install, no other program, no account. The operator turns it on with `setr voice_enabled 1` in `server.cfg`; how far each voice carries is
`voice_whisperMeters`, `voice_talkMeters` and `voice_shoutMeters`. A player hears those around them, from their side and lower with the distance, six voices at most: the loudest ones. They talk with their
own keys (N by default, left ALT for the radio, F11 to whisper, talk or shout), which they change in the settings of the game, "Server key bindings". On a controller, where the game already takes every button, they
choose there the one they give to their voice. **Nothing else opens a microphone: no script, no server.**
Their lips move while they speak, on every screen: nothing to write for it.

The server decides who hears whom. A script adds radios, calls and silence to it:

```lua
-- server: the police radio follows the job; your own job resource fires this event: TriggerEvent('jobs:duty', player, 'police', true)
AddEventHandler('jobs:duty', function(player, job, on)
    if job ~= 'police' then return end
    if on then AddPlayerToVoiceChannel(player, 911) else RemovePlayerFromVoiceChannel(player, 911) end
end)

-- server: without a call, SetPlayerVoiceCall hangs up
local function HangUp(a, b)
    SetPlayerVoiceCall(a)
    SetPlayerVoiceCall(b)
end

-- server: two players on the phone; to be called once both have accepted
local function Call(a, b)
    local id = ('%d-%d'):format(a, b)
    if SetPlayerVoiceCall(a, id) and SetPlayerVoiceCall(b, id) then return true end
    HangUp(a, b) -- one of them has just left
    return false
end
```

- A channel or a call is a number or a name of yours. A player is on eight channels at most, and talks on one: `SetPlayerVoiceChannel` chooses it. `AddPlayerToVoiceChannel(player, channel, false)` only lets them listen.
- `SetPlayerVoiceMuted(player, true)` silences a player for everyone: the dead, or someone in a cell.
- What a resource decided goes away with it: decide it again when it starts.
- Macca draws nothing in the game: on the client, `GetTalkingPlayers()` and `GetVoiceState()` give all you need for a sign of your own ([`macca-example-voice`](<../../server/resources/[examples]/macca-example-voice>) is one to copy), and `SetPlayerVoiceVolume(player, volume)` a volume for each player.

**On another machine.** A big server can give the voices to a machine of their own: they leave the game server entirely. On that machine, `macca-server --voice` and its `voice.cfg`; on the game server,
`set voice_server "<address>:30122"`; in the `secrets.cfg` of both, the same `voice_key`. Your scripts do not change. If that machine falls, the game goes on without voices, and they come back with it. One
machine can serve several game servers.

### Values written by address

Some natives write part of their answer into variables of the caller. Macca holds these variables: pass only what the
native reads, and take the values after the result, in the order of its page.

```lua
local minimum, maximum = GetModelDimensions(GetHashKey('akane'))
```

### Low-level call

`Macca.InvokeNative` calls an available native by its name:

```lua
local pos = Macca.InvokeNative('GetEntityCoords', Macca.EntityRef(ped), true, Macca.ResultAsVector())
```

- each argument takes the place its Lua kind gives it: an integer one slot, a float a 32-bit float, a boolean, a
  string its address, a `vector3` sixteen bytes; **`Macca.EntityRef(entity)`** for an entity (a bare integer stays
  an integer);
- the result is read through a marker: `Macca.ResultAsInteger()`, `ResultAsLong()`, `ResultAsFloat()`,
  `ResultAsVector()`, `ResultAsString()`, `ResultAsBoolean()`, `ResultAsEntity()`, `ReturnResultAnyway()` (the raw
  slot). Without a marker, nothing is returned.

A native that is not available is refused before reaching the game. So is an experimental or unnamed one, unless you allowed
them on a server of your own PC: [Natives to find](../reference/README.md#natives-to-find) says how.

### Your own texts in the display of the game (client)

The game shows your texts with its own look: [`UiFeedPostTicker`](../reference/functions/UiFeedPostTicker.md) (a line),
[`UiFeedPostToast`](../reference/functions/UiFeedPostToast.md) (a notification), [`UiFeedPostHelp`](../reference/functions/UiFeedPostHelp.md)
(a help text), [`UiFeedPostCentral`](../reference/functions/UiFeedPostCentral.md) (a big message),
[`UiFeedPostMission`](../reference/functions/UiFeedPostMission.md), [`UiFeedPostGameUpdate`](../reference/functions/UiFeedPostGameUpdate.md),
[`UilogSetCachedObjective`](../reference/functions/UilogSetCachedObjective.md) (the objective),
[`UiPromptSetLiteralText`](../reference/functions/UiPromptSetLiteralText.md) (a prompt),
[`BusyspinnerSetText`](../reference/functions/BusyspinnerSetText.md) and [`SetBlipName`](../reference/functions/SetBlipName.md).
[`UiFeedPostCinematicTicker`](../reference/functions/UiFeedPostCinematicTicker.md) shows a short line during a scene, and
[`UiFeedRemoveMessage`](../reference/functions/UiFeedRemoveMessage.md) takes a message back before its time.

Inside a text:

| Write | For |
|---|---|
| `~INPUT_CONTEXT~` | the key or the button of a control, with the icon of the game. Capitals only; the names are in [controls.md](../reference/controls.md) |
| `~COLOR_RED~`, `~COLOR_GREEN~`, `~COLOR_BLUE~`, `~COLOR_YELLOW~`, `~COLOR_ORANGE~`, `~COLOR_PURPLE~`, `~COLOR_PINK~`, `~COLOR_GOLD~`, `~COLOR_GRAY_LIGHT~`, `~COLOR_GRAY_MID~`, `~COLOR_WHITE~`, `~COLOR_BLACK~` | a colour, until `~s~` |
| `<font color="#ff8800">...</font>` | any colour |
| `<b>...</b>` or `~h~...~h~`, `<i>...</i>` | bold, italic |
| `~n~` or a line break | a new line |

```lua
UiFeedPostHelp('Press ~INPUT_CONTEXT~ to open the ~COLOR_YELLOW~garage~s~', 5)
```

The short colours of the previous game (`~r~`, `~g~`, `~y~`...) do not exist. A text is cut at about 500 bytes.

### The music of the game (client)

[`SetMusicVolume`](../reference/functions/SetMusicVolume.md) lowers all the music of the game (race and mission music, radio, score), like the music
slider of its options: `SetMusicVolume(-6)` is about half as loud, `SetMusicVolume(-99)` silent, `SetMusicVolume(0, 2)` brings the game's volume back in
two seconds. Sound effects and voices keep theirs. When your resource stops, the game's volume comes back.

### Scripts written for the previous game

Macca keeps to the natives of this game and to its way of doing things. A script of the previous game does not run as it is: many
natives have the same name, but some take other arguments, and animations, models, weapons, blip icons, sounds and textures have
other names. Convert the script; Macca does not imitate the previous game.

Most of the time this game has its own way, and it looks better:

| In the previous game | In this one |
|---|---|
| a help text, "Press E" | a prompt at a place, or attached to a car or a head (attribute 26 of [`UiPromptSetAttribute`](../reference/natives/HUD/UiPromptSetAttribute.md)): `UiPromptRegisterBegin`, `UiPromptContextSetPoint`, [`UiPromptSetLiteralText`](../reference/functions/UiPromptSetLiteralText.md) |
| a notification | [`UiFeedPostToast`](../reference/functions/UiFeedPostToast.md), [`UiFeedPostTicker`](../reference/functions/UiFeedPostTicker.md) |
| a subtitle with the objective | [`UilogSetCachedObjective`](../reference/functions/UilogSetCachedObjective.md), then `UilogPrintCachedObjective` |
| "Mission passed" | [`UiFeedPostCentral`](../reference/functions/UiFeedPostCentral.md), [`UiFeedPostMission`](../reference/functions/UiFeedPostMission.md) |
| the name of a blip | [`SetBlipName`](../reference/functions/SetBlipName.md) |
| a marker in the world | [`DrawMarker`](../reference/functions/DrawMarker.md), with the three shapes of this game: an arrow, a cylinder and a ring |
| a Scaleform movie (`RequestScaleformMovie`, the instructional buttons, the big "wasted" text) | this game has no native for scripts to show one: its movies serve the game alone. The lines above cover the usual ones, and a [page](#11-web-interface-nui) of your own does the rest |

- What this game has nothing for is in a file of its own, `macca-compat.dll`: a free text anywhere on the screen, a text typed by
  the player, lines and shapes in the world. The list is in [compat](../reference/compat/), the rules in
  [its contract](../contracts/compat.md). Without that file these functions do not exist; nothing else changes.
- The shapes in the world of `macca-compat.dll` are not drawn with `Macca.exe` yet. `DrawMarker` is drawn by the game itself.
- [`GetWorldCoordFromScreenCoord`](../reference/functions/GetWorldCoordFromScreenCoord.md) gives the line that goes from the camera through a
  point of the screen, the mouse or the middle. With a ray, a script knows which vehicle, person or object the player points at.
- `CreateObject` and `CreateObjectNoOffset` create an object, and `SetVehicleNumberPlateText` writes a plate: the game has no
  native for them, so Macca provides them.
- The libraries of Lua can be completed (`function math.round(x)`): each resource has its own.
- Your own global function wins over the native of the same name.

### Hiding the HUD (client)

The game draws its HUD as numbered **components**, from 0 (the root) to 124; all but number 49 have a name. A resource
hides one of them:

- `HideHudComponentThisFrame(component)`: hidden for this tick; call it **every tick** (in a `Wait(0)` loop), as in
  earlier games. When no resource asks any more, the game shows it again on its own.
- `SetHudComponentHidden(component, true)`: hidden **without a loop**, until `SetHudComponentHidden(component, false)`
  or until the resource stops.
- `DisplayRadar(false)`: the same for the minimap (component 34), until `DisplayRadar(true)`.

```lua
CreateThread(function()
    while racing do
        HideHudComponentThisFrame(37) -- wanted stars
        HideHudComponentThisFrame(36) -- reticle
        Wait(0)
    end
end)
```

- A number outside 0 to 124 is a Lua error. Nothing changes the player's own settings.
- Hiding a component hides what it contains. The cash and the feeds are split into several components: hide each.
- The cash, the player bars and the vehicle card are only shown now and then: hiding them matters when they appear.
- A feed message already on screen may expire while hidden: hide a feed before its message arrives.

Every component, its number, its name and what it shows: the table in
[HideHudComponentThisFrame](../reference/functions/HideHudComponentThisFrame.md) (the same in
[SetHudComponentHidden](../reference/functions/SetHudComponentHidden.md) and [DisplayRadar](../reference/functions/DisplayRadar.md)).

### Changing the texts of the game (client)

Every text the game shows has a label: a line of the pause menu, a place on the map, a prompt. [`SetGameText`](../reference/functions/SetGameText.md)
puts yours in its place, for this player, for as long as the resource runs.

1. Open the screen you want to change, then the F8 console, and type `gametexts`: it lists the last texts the game showed, the newest first, each with its
   hash. `gametexts garage` keeps those that say "garage".
2. Give that hash to `SetGameText`:

```lua
SetGameText(0x1A2B3C4D, 'LUCKY CITY')       -- a hash given by gametexts
SetGameText('blip_store_gun', 'Lucky Guns') -- a label whose name is known
SetGameText('blip_store_gun', nil)          -- the one of the game is back
```

- It shows everywhere the game uses this label. The game asks for a text when it builds a screen: set yours when your resource starts, a menu already open
  keeps the old one until it opens again.
- [`GetLabelText`](../reference/compat/GetLabelText.md) reads yours while it is there.
- Your text is the same in every language: [`GetPlayerLanguage`](../reference/functions/GetPlayerLanguage.md) tells the one of the player.
- To write something new on the screen instead, see [Your own texts in the display of the game](#your-own-texts-in-the-display-of-the-game-client).

## 11. Web interface (NUI)

A resource that declares `ui_page` has a web page (HTML, CSS, JavaScript) that the game draws **over its image, in
its window**. Chromium runs in a separate program (`macca-nui`), without a window, next to the game. All pages share
one browser: a root page, and one full-screen frame per resource, in start order (the last one on top).

| Where | What exists |
|---|---|
| manifest | `ui_page 'web/index.html'` (in the resource folder, added to the served files automatically); of the resource, the page only loads the files of `files { }`; `ui_hosts { }`: the sites it may read ([below](#reading-the-internet)) |
| Lua | `SendNUIMessage(table)`, `SendNuiMessage(json)`; `RegisterNUICallback(name, function(data, cb) ... end)` |
| page | `window.addEventListener('message', e => ...)` receives `e.data`; ``fetch(`https://${GetParentResourceName()}/${name}`, { method: 'POST', body: JSON.stringify(data) })``; its files at `https://macca-nui-<resource>/...` (or `nui://<resource>/...`) |

- **A page is locked in**: it runs in the sandbox of Chromium, without access to the files, the windows or the network of the player's computer. Macca
  hands it its own files, and what it may read of the Internet ([below](#reading-the-internet)).
- A page plays its own sounds (`<audio>`, Web Audio) without waiting for a click. They come from another program than the
  game: the volume sliders of the game's options do not change them, so give your players a setting for them.
- **Not yet**:
  - a remote `ui_page` (`https://...`) is refused: put the site in an `<iframe>` of your page; no WebRTC;
  - the image goes through the CPU; only what changed is copied, and nothing when the page is fully transparent.
- Example: the `macca-example-page` resource (the `page` command). The page's files come from the server and are
  served from the game's memory.

### Messages and data

- A message sent before the page has loaded waits for it.
- Several messages in the same frame leave together: no need to group them yourself.
- `cb(value)`: a string is sent as is, any other value as JSON; one answer only. The handler may wait (`Wait`) before
  answering; without an answer 2 s after the script
  received the call, the page receives 504. While the game has not handed it over yet (it is loading), the page waits up to 30 s. A callback the
  resource does not listen to: 404 at once.
- **What a callback carries**: the page sends up to 16 MB of text (JSON, or a picture in base64), never a file or a `Blob`. Without a body
  (`fetch(url, { method: 'POST' })`), `data` is an empty table. The answer arrives whole, whatever its length. What is refused is told in the
  F8 console, with the name of the callback, and the page receives 413 (too long) or 415 (a file).
- A callback only reaches its own resource's handlers: two resources can each have their own `close`. It is the **client** script that answers, not the server. For a purchase, the client passes the choice on with
  `TriggerServerEvent`, and the server alone checks where the player is, the price and their money; show "bought" when it has said so.
- `RegisterNUICallback(name, f)` listens to the event `__macca_nui:<name>`.
- What the page writes to its console (`console.log`, errors) is written to the F8 console, with the resource.
- **A picture, a sound or a font of another resource**: `nui://<resource>/img/chair.png` (or `https://macca-nui-<resource>/img/chair.png`), as long as that
  resource is started and names the file in `files { }`. It needs no page of its own. `fetch` only reads the files of your own resource. What is
  missing is told in the F8 console.
- **Copy a text for the player**: `navigator.clipboard.writeText(text)` and `document.execCommand('copy')` work without a click, for 64 KB at most,
  while the game is in front of the player. The F8 console says which resource copied. A page cannot read the clipboard.

### Keyboard, mouse and gamepad

- [SetNuiFocus](../reference/functions/SetNuiFocus.md) gives the keyboard, the mouse or both to the page, the last one that
  asked first; [SetNuiFocusKeepInput](../reference/functions/SetNuiFocusKeepInput.md) lets the game keep its controls meanwhile.
- While a page has the focus, `navigator.getGamepads()[0]` gives it the gamepad, as in a browser (`mapping: 'standard'`: buttons, triggers,
  sticks), and `gamepadconnected` is fired the first time. It is `null` until the player touches the gamepad: that first button counts. A button
  held when the page takes the focus counts once released. The game receives the gamepad too: turn its controls off while your page is open
  ([DisableAllControlActions](../reference/natives/PAD/DisableAllControlActions.md)). `Macca.exe` reads the gamepads that Windows gives through
  XInput; with a launcher at [version 9 of the contract](../contracts/bridge-host.md#version-9), every gamepad the game knows.
- **A menu that lets the player walk** shares the gamepad with the game, where the D-pad also takes out the phone, opens the radio or changes
  character. While it is open, at every frame, keep its buttons with [SetInputExclusive](../reference/natives/PAD/SetInputExclusive.md): the other
  actions of the game on the same button are off for that frame. In a vehicle, three of them still pass (the character wheel, the radio, getting
  out), so turn them off too:

  ```lua
  -- client, in the loop of the open menu
  for _, control in ipairs({ 'input_frontend_nav_up', 'input_frontend_nav_down', 'input_frontend_nav_left', 'input_frontend_nav_right',
      'input_frontend_accept', 'input_frontend_cancel', 'input_frontend_y' }) do SetInputExclusive(2, control) end
  for _, control in ipairs({ 'input_show_switch_character', 'input_character_wheel', 'input_veh_next_radio', 'input_veh_prev_radio', 'input_veh_exit' }) do
      DisableControlAction(0, control, true)
  end
  ```

- **No single button is free to open a menu**, on foot and at the wheel. Use two: `macca-admin-menu` opens with RB held, then D-pad left (two
  `RegisterKeyMapping`, so the player can change each).

### What a page costs

- **What an animated page costs**: a still page costs nothing. When something moves, Chromium paints the area around everything that changed, on
  the processor, then only what is different from the image before is copied.
  - A page without the focus is painted at the pace of the game (10 to 60 images per second); a page with the focus, and the loading screen, at 60.
  - `Macca.exe` takes the rows between the first and the last one that changed: keep what moves at the same moment on the same band of the screen.
    A launcher that reads the tiles of the image ([version 9](../contracts/bridge-host.md#version-9)) takes small tiles of 256 x 16 pixels, wherever
    they are.
  - What stays expensive is a veil, a blur or a canvas over the whole screen: animate `transform` and `opacity` on small blocks, and hide
    (`display: none`) what is not shown.
- **Draw when your script says something, not all the time**: a `requestAnimationFrame` loop that never stops takes the processor from the game,
  even when nothing moves. Ask for one frame when a message arrives, draw, then let the page sleep:

  ```js
  let latest, asked = false;
  addEventListener('message', (event) => {
      latest = event.data;
      if (asked) return;
      asked = true;
      requestAnimationFrame(() => { asked = false; draw(latest); });
  });
  ```

### Reading the Internet

A page can show what comes from the Internet:

| What | From where | To declare |
|---|---|---|
| images, sounds, videos, fonts and their style sheets | every site | nothing |
| data (`fetch`, WebSocket), scripts, frames (`<iframe>`) | the sites of your manifest | `ui_hosts` |

```lua
ui_page 'web/index.html'
files { 'web/**/*' }
ui_hosts { 'api.example.com', '*.example.org', 'live.example.com:8443' }
```

- `'*.example.org'` is `example.org` and everything below it. `'*'` opens every site: keep it for a page that cannot know them in advance.
- **A site you forgot** is written in the F8 console, with the line to add to the manifest: `ui_host 'api.example.com'`.
- Your page reads the answer of a declared site even when that site did not plan for it (no CORS header to ask for, no proxy to rent).
- `https://` and `wss://` only.
- To keep the images and sounds to a few sites too: `ui_media_hosts { 'cdn.example.com' }`.
- **Never this PC nor its local network**, even with `'*'`: a page cannot look at the player's router, printer or programs.
- **What the page asks, the player's PC asks**: the site sees the player's IP address, and everything in a page can be read by the player. A key to
  a paid or private service stays on your server: [PerformHttpRequest](../reference/functions/PerformHttpRequest.md) there, and an event to the client.
- Cookies are forgotten at the end of the game, and nothing is kept on the disk.

### While you build a page

With [Vite](https://vite.dev) (Svelte, React, Vue, TypeScript or none of them), a change saved in your editor appears in the game at once, without restarting anything.

1. Start Vite in the folder of the page: `npx vite`. It tells its address, `http://localhost:5173/`.
2. In the game, on a server that runs on your PC, open the F8 console: `nuidev garage http://localhost:5173/`, with the name of your resource.
3. Write. The page keeps its state when your framework knows how to replace a component alone; else it reloads.

The page is served under its usual address: its callbacks, `GetParentResourceName()` and the messages of your scripts work as usual. A page that waits for a message sent once, when the
resource starts, does not receive it again when it reloads: let it ask for its state with a callback. `nuidev garage` alone goes back to the files of the resource. To have it in every session, write it in your
`server.cfg`: `setr nui_devPages "garage http://localhost:5173/"` ([nui_devPages](../reference/convars/nui_devPages.md)).

For your players, build it into the files the manifest names: in `vite.config`, `base: './'` and `build: { outDir: '../web' }`; in the manifest, `ui_page 'web/index.html'` and
`files { 'web/**/*' }`.

### Loading screen

The player sees a loading screen **over the game and every other page** from the start until the server closes it.
By default it is Macca's own: the name in the middle, a sentence in several languages, what is loading (connection,
resources received, the game, the session, the character, the world, the server's resources) and a progress bar. A server shows its own with a resource that declares
`loadscreen 'html/index.html'`: it replaces Macca's as soon as the resources have arrived.

- The first resource by name that declares one is used.
- It never takes the keyboard or the mouse. The other resources are not started yet: it shows the files of its own.
- **Give it a resource of its own.** It shows while the player waits at the door, before
  [`playerConnecting`](../reference/events/playerConnecting.md) has accepted them: someone you then refuse can read every file of that resource. Everything else (scripts, pages,
  models) arrives encrypted, and opens only once the player is accepted. The server's console says when a loading screen shares its resource with client scripts.
- **Macca closes it once the player has arrived**: when the game camera has joined the player, or 30 s after the
  client is ready. A resource can close it earlier with
  [ShutdownLoadingScreen](../reference/natives/SCRIPT/ShutdownLoadingScreen.md) (the optional `macca-spawn` does,
  once the player is placed). If the loading screen's resource declares `loadscreen_manual_shutdown 'yes'`, Macca
  leaves it open and only [ShutdownLoadingScreenNui](../reference/functions/ShutdownLoadingScreenNui.md) closes it.
- The page receives the steps of the start, `{ type: 'loadingStep', step, language }`, and the lines of what is
  loading, `{ type: 'loadingLog', code, language, ... }`; `language` is the one the player chose in the launcher (`de`,
  `zh-Hans`...), so fall back to one you have; the code `waiting` brings the `text` of `deferrals.update`, and the screen
  stays open until the server lets the player in. A client script can send it more with
  [SendLoadingScreenMessage](../reference/functions/SendLoadingScreenMessage.md).
- For a bar, use `{ type: 'loadingProgress', fraction }`, sent five times a second: how far the start is, from 0 to 1. Macca works it out from the
  last starts of that computer, and holds it back while files are still downloading. The steps say what is loading, not how much is left: one of
  them lasts almost the whole time.

## 12. What the layer guarantees

- A script error is written with `[resource]`, what was running (a thread, a handler of some event, the command, the
  export) and the stack trace. It only stops the thread where it happened.
- An error raised by a layer function (a wrong argument...) is an ordinary Lua string, with the calling script's file
  and line: `pcall` catches it, `..` concatenates it.
- Nothing is shared between two resources or between the two sides: everything is copied.
- The client tick never blocks; when nothing is due, it only looks at its queues and the clock.

## 13. What it costs

Measured without the game, on an optimized build:

| What | Cost |
|---|---|
| Idle client tick, ten resources running | 46 ns |
| Ten threads doing `Wait(0)` every frame | 3.8 µs (0.4 µs per thread) |
| Ten resources, each a thread per frame with 3 natives and a distance | 17 to 24 µs, without the time spent in the natives |
| A local event delivered to ten resources (a table argument) | 30 µs |
| An export called from one resource to another | 1.4 µs |
| A client, server, client network event round trip | 6.1 µs of work, both sides included |
| Yielding and resuming (Lua alone) | 68 ns |
| A failing `pcall` | 2.2 µs |

A caught error is expensive under Luau: `pcall` and `error` are not meant for the usual path of a script that runs
every frame. A new Luau state weighs about 420 KB, so 200 resources take about 84 MB.

Good habits: no permanent `Wait(0)` thread without a reason, a `Wait` that matches what you watch, no event every
frame. At 120 frames per second a frame lasts 8,333 µs: ten resources that each run every frame take less than 1 % of
it.
