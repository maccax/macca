# How Macca is built

The main parts of Macca and the reasons behind our choices. This page is enough to know where to work.

## The parts

```
   Player's PC                                              Server's PC
 ┌───────────────────────────────┐                      ┌──────────────────────┐
 │  Game + bridge ◄── memory ──► │                      │  macca-server        │
 │  (the player's Lua scripts)   │                      │   - Lua scripts      │
 │       │                       │                      │   - shared world     │
 │       ▼            macca-net ◄┼──── QUIC network ────┼►  - rights           │
 │  macca-nui (web pages)        │                      │                      │
 └───────────────────────────────┘                      └──────────────────────┘
```

| Part | What it does | Where |
|---|---|---|
| `macca-server` | runs the resources, holds the world and the rights | `server/` |
| `macca-net` | holds the player's connection to the server | `server/crates/macca-net` |
| the Lua layer | runs the resources, for the player and for the server | `crates/macca-resources` |
| the link | connects the game and `macca-net` through the PC's memory | `crates/macca-link` |
| a sealed file | a file of a server, compressed then encrypted, as it travels and as the player keeps it | `crates/macca-sealed` |
| the synchronization | the format of positions and messages | `crates/macca-sync` |
| the player's side of it | shows the other players, their vehicles, the passers-by ([guide](sync/guide.md)) | `crates/macca-sync-client` |
| the bridge | runs in the game: the console, the pages, the scripts, and the line above ([bridge.md](bridge.md)) | `crates/macca-bridge` |
| what the bridge can ask the game | the list of functions, and the shared types | `crates/macca-game-api` |
| `macca-game.dll` | knows the game, and does what the bridge asks | already built |
| `macca-scripts.dll`, `macca-events.dll` | what is known of the scripts and the events of the game: lists, one file per subject | already built |
| `macca-nui` | shows the web pages of resources | already built |
| the launcher | installs, updates, joins a server | already built |
| the web console of a server | shows it, says who is slow, restarts it, on its own machine only ([guide](server/console.md)) | `apps/server-console` |

## Inside `server/crates`

| Crate | What it does |
|---|---|
| `macca-network` | the QUIC network, for the server and for the player |
| `macca-content` | sends the files of resources to players, signed and encrypted |
| `macca-world` | the shared world: who sees whom, and how often |
| `macca-database` | what `Database` and `Sqlite` ask: MariaDB, MySQL, PostgreSQL, and one file per resource |
| `macca-net` | the player's network program |
| `macca-console` | gives the page of the web console to this machine, and says who may enter ([contract](contracts/console.md)) |
| `macca-bench` | measures how the server holds with many simulated players, in memory |
| `macca-e2e` | tests the whole chain, and broken data on purpose |

## Our choices

### Rust, for the foundation

A multiplayer platform constantly receives data sent by strangers. Rust prevents most memory errors, one of the first causes
of crashes and security problems, without losing speed.

### Luau, for scripts

Luau is a version of Lua designed to run scripts written by anyone, quickly and safely. We compared it with Lua 5.4 before
choosing:

| Measure | Lua 5.4 | Luau |
|---|---|---|
| Distance between two points | 739 ns | 37 ns |
| An event with a table | 805 ns | 530 ns |
| A computing loop, per turn | 6.6 ns | 1.8 ns |

In return, each resource uses a little more memory. A script can neither read the files of the PC nor start a program, and an
endless loop is stopped instead of freezing the game.

A resource can also be written in [JavaScript or TypeScript](scripting/javascript.md): QuickJS-ng runs it, next to Luau, with the same functions.

### QUIC, for the network

QUIC is the modern protocol behind a large part of the web.

- **Everything is encrypted**, with nothing to set up.
- **Two lanes in one connection**: a fast one for positions, where a lost packet is not sent again; a reliable one for events,
  where nothing is lost.
- **A lost packet does not block the others.**
- A short outage is resumed without leaving the server.

### A separate network program

The game never talks to the Internet directly: `macca-net` does. If it stops, only the connection to the server is lost. It can
also be tested and improved without starting the game.

### Real web pages for interfaces

Interfaces are written in HTML, CSS and JavaScript, with tools everybody knows. They run in a separate program, and a page only
loads the files of its own resource.

### The server decides

The player **proposes**, the server **checks**. No value is trusted because a player sent it. This is the most important rule
of the project, for our code as for your resources.

### Flexible rules at first

By default, a server sanctions nobody automatically. Each server then chooses how strict it wants to be.

## What is not described here

We do not publish how the built parts work, nor our checks against cheating. This is not a lack of trust: it protects players
and servers. Security questions are asked in private, through [SECURITY.md](../SECURITY.md).
