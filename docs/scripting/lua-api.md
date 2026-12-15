# Macca Lua API

What a resource can do, on the client and on the server. Resources run on a Macca server; players receive them when
they join in Multiplayer mode. Story mode runs the game alone, without resources.

- What does not exist yet: [missing.md](missing.md).
- Each function and native, one by one: [the reference](../reference/README.md).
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
| `name`, `author`, `version`, `description` | metadata. Write `name` equal to the folder name; anything else is noted in the log without blocking. `lua54` is not needed: everything runs on Luau, and a manifest that keeps it works the same |
| `shared_scripts`, `shared_script` | loaded on both sides, before the others |
| `client_scripts`, `client_script` | loaded on the client |
| `server_scripts`, `server_script` | loaded on the server |
| `files`, `file` | the files the client may read with `LoadResourceFile` |
| `dependencies`, `dependency` | resources to start before this one. An entry that starts with `/` is ignored |
| `data_scripts`, `data_script` | data scripts (prefix `dt_`): recognized, not run yet |
| `exports`, `server_exports` | the old declaration (a global function of the same name): accepted, with a note |
| any other word | free metadata, read with `GetResourceMetadata` |

- A list (`keys { 'a', 'b' }`) is stored under the singular key, item by item; `key 'value' { ... }` also stores
  `key_extra` (the table, as JSON).
- Wildcards in file lists: `*`, `?`, and `**` for any depth (`'modules/**/cl_*.lua'`). The files of a pattern are
  taken in name order; a file named twice is loaded once.
- `'@other-resource/path.lua'` loads a file of another resource into this one.
- A path never leaves the resource folder: `..`, absolute paths and drive letters are refused.

### `server.cfg`, `config_sv.cfg`, `config_cl.cfg`

At the root of the server's `data` folder: `server.cfg` (or the older `resources.cfg`), one command per line,
comments with `#` and `//`, double quotes for a value with spaces. `server.cfg` reads `config_sv.cfg` (the server's
settings) and `config_cl.cfg` (the settings it imposes on players, with `setr`). A new server also gets
`permissions.cfg` (the rights).

| Command | What it does |
|---|---|
| `ensure <resource>`, `start <resource>` | starts the resource at launch |
| `ensure [category]` | every resource of the category, in name order |
| `stop <resource>` | removes it from what comes before |
| `set <name> <value>`, `sets <name> <value>` | a server convar |
| `setr <name> <value>` | a replicated convar: the client sees it too |
| `exec <file.cfg>` | reads another `.cfg` file of the folder, at this place |
| `add_ace <principal> <object> allow` or `deny`; `remove_ace` (same words) | the server's rights list (§ 6): allows or denies an object to a principal, or removes the entry |
| `add_principal <child> <parent>`; `remove_principal` (same words) | the child has everything the parent has; or removes the link |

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
- **Server**: its own thread; player events are handled as soon as they arrive, and threads (`Wait`) advance every
  20 ms.

When a player joins, the server tells them which resources are running, and the client starts them in the same
order. `start`, `stop` and `restart` apply to both sides.

An error in a resource stops neither the other resources nor the game: it is written to the console and the log,
with the file and the line. A file with an error does not prevent the next files from loading.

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

**The guard.** A script that never yields (a loop without `Wait`) is stopped after 5 seconds instead of freezing the
game. The faulty thread, handler, command or export is dropped, and the console says "script stopped" with the file
and the line; the other threads and resources go on. A `pcall` does not catch it: the guard takes control away from
the script, it does not raise an error. Two cases are exceptions, where Lua cannot take control away: the body of a
file (which is not in a thread) and a function called by the Lua library (`table.sort`, `string.gsub`, a
`__tostring`). There, the guard raises an ordinary error. The guard is meant for mistakes, not for a script that
tries to escape it. It costs nothing until it acts.

**The budget.** A resource that takes more than 2 ms in one client tick (10 ms on the server) is reported on the
console, at most once every 5 seconds.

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
| `TriggerLatentServerEvent(name, rate, ...)`, `TriggerLatentClientEvent(name, target, rate, ...)` | none | accepted; **same path as the others**, the rate is ignored |

- **An event from the other side is only delivered to resources that declared it with `RegisterNetEvent`.**
  Otherwise it is refused and logged (at most one line every 5 seconds per event).
- On the server, `source` is the number of the player who sent it; on the client, `source` is 65535.
- Arguments cross the network as msgpack.
- The server never trusts the client: check the type and the size of what you receive.
- A **function** does not cross the network: it arrives as `nil`, and the sender's log says so.
- An event (name and arguments) larger than 128 KiB is not sent, and the log says so.
- Rate limit per player: 50 events per second with a burst of 200, and 128 KiB per second with a burst of 384 KiB.
  Beyond that the event is refused and logged; **the player is not kicked**.

### Shared time and grouped sending

| Function | Side | What it does |
|---|---|---|
| `GetServerTick()` | both | the number of the server's last tick (60 per second by default: `set scripting_serverTickRate` in `config_sv.cfg`, from 30 to 120); on the client, the one received, extended with the clock; `nil` before the first answer |
| `GetNetworkTime()` | both | the session's shared time, in milliseconds (on the client: estimated with the server, monotonic); `nil` before the first answer |
| `GetNetworkTimeStatus()` | both | returns `nowMs, ageMs, rttMs, uncertaintyMs, live, correctionMs` from one clock reading, or a single `nil` on a client without a session or a valid first reply |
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

Events fired by the layer (the resource name as argument, unless stated otherwise):

| Event | Side | When |
|---|---|---|
| `onResourceStarting` | both | before loading; **cancellable** with `CancelEvent()`: the resource does not start |
| `onResourceStart` | both | the resource is loaded (it receives it itself) |
| `onClientResourceStart`, `onServerResourceStart` | client, server | right after |
| `onResourceStop` | both | the resource is about to stop (it receives it; what follows a `Wait` will not run) |
| `onClientResourceStop`, `onServerResourceStop` | client, server | right after |
| `playerJoining` | server | a player is admitted; `source`: their number; argument: their number as a string |
| `playerDropped` | server | a player leaves; `source`: their number; argument: the reason |

Stopping a resource first stops the resources that depend on it; restarting it restarts them after. A resource may
restart or stop itself (`ExecuteCommand('restart ' .. GetCurrentResourceName())`): the running script finishes, and
the Lua state is destroyed after.

`playerConnecting` and its deferrals do not exist. After a `DropPlayer`, the player does not come back before the
game is launched again.

## 6. Commands and the console

| Function | Side | What it does |
|---|---|---|
| `RegisterCommand(name, f, restricted)` | both | adds a command: `f(source, args, text)`; the name is case-insensitive |
| `ExecuteCommand(text)` | both | runs a command line |
| `RegisterKeyMapping(command, description, 'keyboard', key)` | client | binds a command to a keyboard key (`F6`, `E`, `LMENU`, `NUMPAD5`...): the key runs it as if typed in the console; `+name` on press, `-name` on release |

- `args`: the words of the line (double quotes keep spaces); `text`: the whole line.
- `source`: `0` on the client and for the server console; the player's number when the command comes from a client.
- A command the client does not know goes to the server.
- `restricted`: on the server, only a player with the right `command.<name>` may run it (see "Rights" below);
  without `restricted`, every player may, unless denied.
- `RegisterKeyMapping`: the default key only (players cannot change it yet), the keyboard only (another family,
  `mouse_button` or `pad_digitalbutton`, is noted once, without an error). Keys do not reach bindings while one of
  the game's menus (F1, F8) or a focused web page takes them.

The game's F8 console, in Multiplayer mode, shows `print` output, errors and refusals, and takes commands. Commands
that manage resources go to the server, which allows them according to its rights; the server console, in its
window, takes the same commands:

| Command | What it does |
|---|---|
| `start <resource>` | starts it, with its dependencies |
| `ensure <resource>` | starts it, or restarts it if it is running |
| `stop <resource>` | stops it, and the resources that depend on it |
| `restart <resource>` | stops and starts it again, on both sides (the files are read again) |
| `refresh` | reads the server's resource folder again (new resources, changed manifests) |
| `ressources` | the running resources on each side, with their threads and handlers |
| `resmon` | the mean and maximum time per tick of each resource (last 64 ticks), and its memory |
| `set <name> <value>`, `setr <name> <value>` | sets a convar |
| `add_ace`, `remove_ace`, `add_principal`, `remove_principal` | change the server's rights list |
| `kick <player> [reason]` | kicks a connected player, who reads the reason |
| `ban <player or identifier> <duration> [reason]` | bans a player (see "Kicks and bans" below) |
| `unban <#number or identifier>`, `bans` | lifts a ban; lists the active bans |
| `aide` | the list, with the resources' commands |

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

- An object inherits from its parent: `command.restart` from `command`, then from the root, the empty object
  (`""`). Object names are case-insensitive; principal names are not.
- A principal inherits from its parents, step by step (a loop does no harm); `builtin.everyone` belongs to all.
- **A deny wins over everything**: `add_ace group.admin command allow` then `add_ace group.admin command.quit deny`
  give every command but `quit`.
- A player carries `player.<number>` and `identifier.<identifier>` for each of their identifiers: their address
  (`identifier.ip:127.0.0.1`) and, with a current client, their verified Macca identifier (`identifier.macca:...`).
  Give rights to the Macca
  identifier rather than to the address, which can change or be shared.
- A server command (`start`, `ensure`, `stop`, `restart`, `refresh`, `set`, `setr`, `sets`, the four rights
  commands, `kick`, `ban`, `unban` and `bans`) or a restricted resource command needs `command.<name>`; an open command passes unless denied
  (`add_ace identifier.ip:... command.me deny` closes it to that player).
- The server console has every right, and so does `ExecuteCommand` in a server script. `ExecuteCommand` in a client
  script goes to the server on behalf of the player.
- A refusal is told to the player in their F8 console (`server: access denied for command 'restart' (no permission
  command.restart)`) and written to the server log, at most once every five seconds per player and command. An
  unknown command is told to the player the same way.
- A player who has `command.add_ace` (or the three others) never changes a principal they carry, even by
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
  reads the reason, the end date (UTC) and the ban number. `playerJoining` is never triggered for them.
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

The client only sees replicated convars (`setr`, `SetConvarReplicated`). There are no client-only convars.

### Global state

| Syntax | Side | What it does |
|---|---|---|
| `GlobalState.key` | both | reads a value of the global state; `nil` if it does not exist |
| `GlobalState.key = value`, `GlobalState:set('key', value, true)` | server | sets the value: it reaches every client at once; `nil` removes it |

Each read returns a **copy** (`GlobalState.t.x = 1` changes nothing: set the whole table again). A joining player
receives the current state. The client reads and does not write (an error says so). A value is limited like a
network event (128 KiB). `AddStateBagChangeHandler`, `Entity(e).state`, `Player(p).state` and `LocalPlayer` do not
exist.

## 9. What every resource expects

### Writing

`print(...)` (values separated by a tab) and `Macca.Trace(text)` write to the F8 console and to the game's log.

### Resources

| Function | Side | What it does |
|---|---|---|
| `GetCurrentResourceName()` | both | the resource's name |
| `IsDuplicityVersion()` | both | `true` on the server |
| `GetResourceState(name)` | both | `'missing'`, `'stopped'`, `'starting'`, `'started'`, `'stopping'` (the state **on this side**) |
| `GetNumResources()`, `GetResourceByFindIndex(i)` | both | the resources of the folder (`i` from 0) |
| `GetResourceMetadata(resource, key, i)`, `GetNumResourceMetadata(resource, key)` | both | the manifest's declarations |
| `GetResourcePath(resource)` | both | its folder |
| `LoadResourceFile(resource, path)` | both | the content of one of the resource's files, or `nil` |
| `SaveResourceFile(resource, path, data, length)` | server | writes a file in the resource folder; returns `true` or `false` |
| `GetGameTimer()` | both | milliseconds: game time on the client, time since launch on the server |

`LoadResourceFile` is the **only** way to read a file. The client only reads what the manifest gives it (`files { }`
and its scripts); the server reads any file of a resource. No path leaves the folder (`..`, absolute path, a link to
the outside: `nil`, and the log says so). 64 MiB at most per file.

### Players

| Function | Side | What it does |
|---|---|---|
| `GetPlayers()` | server | the players' numbers, **as strings** |
| `GetNumPlayerIndices()`, `GetPlayerFromIndex(i)` | server | the older way |
| `GetPlayerName(player)` | both | their name (on the client: the local player only) |
| `GetNumPlayerIdentifiers`, `GetPlayerIdentifier(player, i)`, `GetPlayerIdentifiers(player)`, `GetPlayerIdentifierByType(player, kind)` | server | their address, `ip:<address>`, given by the connection |
| `GetPlayerEndpoint(player)` | server | still `127.0.0.1` |
| `GetPlayerPing(player)` | server | Current QUIC round-trip estimate in milliseconds, rounded up to at least 1. Returns 0 for unknown players, local sessions and sessions waiting to resume. Reading it sends no probe. |
| `DoesPlayerExist(player)` | server | |
| `IsPlayerAceAllowed(player, right)` | server | whether the rights list allows `right` to the player, with no deny; `command.<name>` of an open command: yes, unless denied. An absent player: `false` |
| `IsPrincipalAceAllowed(principal, right)` | server | whether the rights list allows `right` to this principal (and those it inherits from), with no deny |
| `DropPlayer(player, reason)` | server | kicks the player: `playerDropped`, and their client stops its resources |
| `PlayerId()` | client | the player's local number (0) |
| `GetPlayerServerId(player)`, `GetPlayerFromServerId(number)` | client | the number the server gave them |
| `GetPlayerPed(-1)` | client | the older way to write `PlayerPedId()` |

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
`{ hash, model, label, category }`: `hash` is the signed hash, like `GetHashKey(model)`; `model` the technical name
(empty when unknown); `label` the displayed name (empty otherwise); `category` the category (car, motorbike,
boat...; for peds: story, service, passers-by, gangs, animals, civilians). `GetAllVehicleModels()` returns the vehicle
names.

### Loading a model (client)

A model is given by its hash (signed or not) or by its name:

- `IsModelValid(model)`, `IsModelInCdimage(model)`: does the game have this model;
- `RequestModel(model)`: asks for it to load and returns at once; the request goes on by itself, renewed every
  6 frames while the model is not there, and given up after 5 s;
- `HasModelLoaded(model)`: true once the model is loaded (false if unknown or not there in time);
- `SetModelAsNoLongerNeeded(model)`: no effect, the game unloads what is no longer used;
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

### Creating a vehicle or a ped, changing ped (client)

**In a thread** (`CreateThread`): creation goes through a game task over several frames, and the call waits for its
result.

- `CreateVehicle(model, x, y, z, heading, network, mission)`: the heading in degrees; `network` and `mission` have no
  effect yet (the vehicle only exists for this player). Returns the vehicle's number, `0` on failure (the reason in
  the F8 console).
- `CreatePed(type, model, x, y, z, heading, network, scriptHost)`: the same; the ped type comes from the model (the
  first argument is read and ignored).
- A model of another kind is refused before reaching the game: a ped for `CreatePed`, a vehicle for
  `CreateVehicle`, from the catalog.
- `ChangePlayerPed(player, ped, b, c)`: the player takes control of this ped, at once. Returns true if done; the
  first and the last two arguments have no effect. The ped left behind stays in the world.

```lua
CreateThread(function()
    local me = PlayerPedId()
    local p, heading = GetEntityCoords(me), GetEntityHeading(me) -- the game's heading is in radians
    local e = CreatePed(4, GetHashKey('ag_beuz_m_00'), p.x + 1.5, p.y, p.z, math.deg(heading), false, false)
    if e ~= 0 and ChangePlayerPed(PlayerId(), e, false, false) then
        print('you are someone else')
    end
end)
```

- `GiveWeaponToPed(ped, weapon, ammo, hidden, equip)`: gives the weapon (the hash of its `weaponspec_...` definition,
  as `GetModelCatalog('weapons')` gives it, or that name); returns at once, the game gives it within a few frames, and
  gifts follow one another; a failure is shown on the console. Ammo, hiding and equipping have no effect yet.

- `DeleteEntity(entity)`: removes a vehicle, a ped or an object, whoever created it, within a frame or two; never your own ped.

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
- missing: `io`, `package`, `require`, `loadstring`, `getfenv`, `setfenv`, `dofile`, `loadfile`, `os.execute`,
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

Only the natives that have been checked can be called, and their arguments are not always what you would expect from
earlier games.

- Each native is a **global function named after it**: `PlayerPedId()`, `GetEntityCoords(ped)`,
  `SetVehicleDensityMultiplierThisFrame(0.1)`. The function is built on first use.
- **Client only**: all client Lua runs in the game's tick, on its thread. On the server, calling a native is a Lua
  error that says so.
- A native that is not available does not exist: calling it gives Lua's ordinary error ("attempt to call a nil value
  (global 'Name')").

What scripts give and receive:

| Kind | From Lua | To Lua |
|---|---|---|
| integer, unsigned, 64-bit integer | an integer (a whole float, a boolean) | an integer |
| float | a number | a float |
| bool | a boolean (or 0 / 1) | a boolean |
| hash | a name (hashed with joaat) or a number | a signed integer |
| entity | an entity number | an entity number |
| vector | a `vector3`, **or three numbers in a row** | a `vector3` |
| string | a string | a string |
| block of N bytes | a string of at most N bytes (`string.pack`) | none |

- An **entity** is an opaque integer: it can be compared and used as a table key; `0` means "no entity". It is only
  valid on this PC and for this session.
- A missing argument is zero, or the native's default. An argument of the wrong kind is a Lua error at the script's
  line.
- Some natives need one of the game's own script machines to be running: those calls are refused.
- `GetEntityHeading` and `SetEntityHeading` are in **radians**; `GetVehicleEngineHealth` returns a share between 0
  and 1.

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

A native that is not available is refused before reaching the game.

### Hiding the HUD (client)

The game draws its HUD as numbered **components**, from 0 (the root) to 124; all but number 49 are named below. A resource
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
- "Verified" components were checked in game; the others come from the game's data and still need a check.
- The cash, the player bars and the vehicle card are only shown now and then: hiding them matters when they appear.
- A feed message already on screen may expire while hidden: hide a feed before its message arrives.

| Number | Component | Status |
|---:|---|---|
| 0 | `ROOT` | to be confirmed |
| 1 | `ACTIVE_WEAPON` | to be confirmed |
| 2 | `AMMO` | to be confirmed |
| 3 | `CASH_PARENT` | verified: cash (with 4) |
| 4 | `CASH_TOPMOST_PARENT` | verified: cash (with 3) |
| 5 | `CASH` | to be confirmed |
| 6 | `CASH_TOPMOST` | to be confirmed |
| 7 | `CASH_BANKED` | to be confirmed |
| 8 | `CASH_BANKED_TOPMOST` | to be confirmed |
| 9 | `CASH_LOOTED` | to be confirmed |
| 10 | `CASH_LOOTED_TOPMOST` | to be confirmed |
| 11 | `CASH_TRACK_TOKEN` | to be confirmed |
| 12 | `CASH_TRACK_TOKEN_TOPMOST` | to be confirmed |
| 13 | `CASH_STASH` | to be confirmed |
| 14 | `CASH_STASH_TOPMOST` | to be confirmed |
| 15 | `CASH_STRIPCLUB` | to be confirmed |
| 16 | `CASH_STRIPCLUB_TOPMOST` | to be confirmed |
| 17 | `CASH_ROBBERY` | to be confirmed |
| 18 | `CASH_ROBBERY_TOPMOST` | to be confirmed |
| 19 | `CASH_NIGHTCLUB` | to be confirmed |
| 20 | `CASH_NIGHTCLUB_TOPMOST` | to be confirmed |
| 21 | `CASH_SOCIAL_MEDIA` | to be confirmed |
| 22 | `CASH_SOCIAL_MEDIA_TOPMOST` | to be confirmed |
| 23 | `FEED_CINEMATIC_TICKER` | to be confirmed |
| 24 | `FEED_HELP` | to be confirmed |
| 25 | `FEED_LOCATION` | to be confirmed |
| 26 | `FEED_MISSION` | to be confirmed |
| 27 | `FEED_SUBTITLES` | to be confirmed |
| 28 | `FEED_TICKER` | to be confirmed |
| 29 | `FEED_TOAST` | to be confirmed |
| 30 | `FEED_TRANSACTION` | to be confirmed: transaction feed |
| 31 | `FEED_TRANSPORTATION` | to be confirmed |
| 32 | `FEED_SCORETIMER_MESSAGE` | to be confirmed: score or timer message |
| 33 | `FEED_AREA_NAME` | to be confirmed |
| 34 | `RADAR` | verified: minimap |
| 35 | `POINTS_OF_INTEREST` | to be confirmed |
| 36 | `RETICLE` | to be confirmed |
| 37 | `WANTED` | to be confirmed |
| 38 | `WEAPON_AND_AMMO` | to be confirmed |
| 39 | `SCORETIMER` | to be confirmed: score and timer |
| 40 | `OVERHEADS` | to be confirmed: overheads above players |
| 41 | `OVERHEAD_NAME` | to be confirmed |
| 42 | `OBJECTIVE` | to be confirmed |
| 43 | `OBJECTIVE_MAP` | to be confirmed |
| 44 | `CACHED_OBJECTIVE` | to be confirmed |
| 45 | `FEED_LHM_TOAST` | to be confirmed: short notification |
| 46 | `QUICK_SELECT` | to be confirmed: quick select |
| 47 | `FEED_SHARD` | to be confirmed: shard message |
| 48 | `FEED_RETICLE` | to be confirmed |
| 50 | `PLAYER_CAMERA_MODE_UI` | to be confirmed: camera mode UI |
| 51 | `HELPER_TEXT` | to be confirmed: helper text |
| 52 | `FEED_MISSION_NAME` | to be confirmed |
| 53 | `TOP_DRAW_CASH` | to be confirmed: cash, top layer |
| 54 | `MP_GENERIC_HUD` | to be confirmed: generic multiplayer HUD |
| 55 | `HUD_MODULAR_BOTTOM_RIGHT_TIMERS` | to be confirmed |
| 56 | `MINI_SCOREBOARD` | to be confirmed |
| 57 | `RADAR_FORCESHOW_WARNING` | to be confirmed |
| 58 | `HANDSLOTS` | to be confirmed: hand slots |
| 59 | `PLAYER_STATUS` | verified: player bars at the top left |
| 60 | `PLAYER_SPECIAL_ABILITY` | to be confirmed |
| 61 | `CELLPHONE` | to be confirmed: cellphone |
| 62 | `PLAYER_HEALTH` | to be confirmed |
| 63 | `PLAYER_STAMINA` | to be confirmed |
| 64 | `PLAYER_ARMOR` | to be confirmed |
| 65 | `NOTIFICATION_CENTER` | to be confirmed |
| 66 | `NOTIFICATION_CENTER_SIMPLE` | to be confirmed |
| 67 | `ITEM_BROWSING_CARD` | to be confirmed: item browsing card |
| 68 | `PLAYER_VEHICLE` | verified: vehicle card (with 95) |
| 69 | `CHARACTER_SWITCH` | to be confirmed |
| 70 | `VEHICLE_TRACKER` | to be confirmed: vehicle tracker |
| 71 | `RACE_COUNTDOWN` | to be confirmed |
| 72 | `BLIP_INFO_CARD` | to be confirmed: blip info card |
| 73 | `CASH_CHANGED` | to be confirmed: cash change |
| 74 | `CASH_CHANGED_TOPMOST` | to be confirmed: cash change, top layer |
| 75 | `UTILITY_BAR_HINT` | to be confirmed: utility bar hint |
| 76 | `NOTIFICATION_BAR` | to be confirmed |
| 77 | `IN_WORLD_INPUT_HINTS` | to be confirmed |
| 78 | `IN_WORLD_INPUT_HINTS_AND_PROMPT_PICKER` | to be confirmed |
| 79 | `QUICK_NAV_PROMPT` | to be confirmed |
| 80 | `WASTED_BUSTED_FAILED` | to be confirmed |
| 81 | `WASTED_BUSTED_FAILED_UNDER_FADE` | to be confirmed |
| 82 | `FEED_TASK` | to be confirmed: task feed |
| 83 | `TASKS_REMINDER` | to be confirmed: tasks reminder |
| 84 | `PLAYER_VEHICLE_FUEL` | to be confirmed: vehicle fuel |
| 85 | `HUD_MODULAR` | to be confirmed |
| 86 | `HUD_MODULAR_TOP_CENTRAL_ELEMENTS` | to be confirmed |
| 87 | `PLAYER_OXYGEN` | to be confirmed |
| 88 | `COMPASS` | to be confirmed |
| 89 | `CENTRAL_FEED_MESSAGE` | to be confirmed |
| 90 | `PLAYER_VEHICLE_METERS` | to be confirmed |
| 91 | `DISCOVERY_PANEL` | to be confirmed: discovery panel |
| 92 | `DIRECTION_INDICATOR` | to be confirmed |
| 93 | `PLAYER_MENU` | to be confirmed: player menu |
| 94 | `PLAYER_MENU_TASKS_LIST_ITEM` | to be confirmed: player menu task list item |
| 95 | `PLAYER_VEHICLE_INFO` | verified: vehicle card (with 68) |
| 96 | `PLAYER_HEAT_INFO` | to be confirmed |
| 97 | `MAP_TOOLTIP_CARD` | to be confirmed |
| 98 | `THREAT_RING` | to be confirmed |
| 99 | `HUD_MICROGAMES` | to be confirmed |
| 100 | `CCTV_INDICATOR` | to be confirmed |
| 101 | `MISSION_COMPLETE_STINGER` | to be confirmed |
| 102 | `PING_WHEEL` | to be confirmed: ping wheel |
| 103 | `PARACHUTE_INDICATOR` | to be confirmed |
| 104 | `TEMPERAMENT_METER` | to be confirmed: temperament meter |
| 105 | `RAMPAGE_ICON` | to be confirmed: rampage icon |
| 106 | `ACTIVITY_HUB_STAT_INFO_PANEL` | to be confirmed |
| 107 | `PICKER_STAT_INFO_PANEL` | to be confirmed |
| 108 | `END_SCREEN_HELP_TEXT` | to be confirmed |
| 109 | `HUD_STAT_INFO_PANEL` | to be confirmed |
| 110 | `BUSY_SPINNER` | to be confirmed: busy spinner |
| 111 | `HUD_POI_TOOLTIP_CARD` | to be confirmed |
| 112 | `STICKY_TOOLTIP_CARD` | to be confirmed |
| 113 | `FEED_MISSION_SPACER` | to be confirmed |
| 114 | `AI_ASSISTANT` | to be confirmed |
| 115 | `SOCIAL_MEDIA_LIVE_STREAM` | to be confirmed |
| 116 | `RADAR_CLOCK` | verified: clock above the minimap |
| 117 | `MAP_CLOCK` | to be confirmed |
| 118 | `MAP_WANTED` | to be confirmed |
| 119 | `MAP_PLAYER_HEAT_INFO` | to be confirmed |
| 120 | `MAP_CASH` | to be confirmed |
| 121 | `MAP_CASH_BANKED` | to be confirmed |
| 122 | `MAP_CASH_LOOTED` | to be confirmed |
| 123 | `PERSISTENT_CENTER_DOT` | to be confirmed |
| 124 | `ARCADE_MENUS` | to be confirmed |

## 11. Web interface (NUI)

A resource that declares `ui_page` has a web page (HTML, CSS, JavaScript) that the game draws **over its image, in
its window**. Chromium runs in a separate program (`macca-nui`), without a window, next to the game. All pages share
one browser: a root page, and one full-screen frame per resource, in start order (the last one on top).

| Where | What exists |
|---|---|
| manifest | `ui_page 'web/index.html'` (in the resource folder, added to the served files automatically); the page only loads the files of `files { }` |
| Lua | `SendNUIMessage(table)`, `SendNuiMessage(json)`; `RegisterNUICallback(name, function(data, cb) ... end)` |
| page | `window.addEventListener('message', e => ...)` receives `e.data`; `fetch(\`https://${GetParentResourceName()}/${name}\`, { method: 'POST', body: JSON.stringify(data) })`; its files at `https://macca-nui-<resource>/...` (or `nui://<resource>/...`) |

- A message sent before the page has loaded waits for it.
- `cb(value)`: a string is sent as is, any other value as JSON; one answer only. The handler may wait (`Wait`) before
  answering; without an answer after 2 s, the page receives 504. A callback the resource does not listen to: 404 at
  once.
- A callback only reaches its own resource's handlers: two resources can each have their own `close`.
- `RegisterNUICallback(name, f)` listens to the event `__macca_nui:<name>`.
- What the page writes to its console (`console.log`, errors) is written to the F8 console, with the resource.
- **Not yet**:
  - `SetNuiFocus` is remembered (`IsNuiFocused`) but does not give the keyboard or the mouse to the page;
  - a remote `ui_page` (`https://...`) is refused, and a page loads nothing outside its files (no web fonts, no images
    from a CDN);
  - the Chromium sandbox;
  - the image goes through the CPU; only changed lines are copied, and nothing when the page is fully transparent.
- Example: the `macca-example-page` resource (the `page` command). The page's files come from the server and are
  served from the game's memory.

## 12. What the layer guarantees

- A script error is written with `[resource]`, what was running (a thread, a handler of some event, the command, the
  export) and the stack trace. It only stops the thread where it happened.
- An error raised by a layer function (a wrong argument...) is an ordinary Lua string, with the calling script's file
  and line: `pcall` catches it, `..` concatenates it.
- Nothing is shared between two resources or between the two sides: everything is copied.
- The client tick never blocks; when nothing is due, it only looks at its queues and the clock.
