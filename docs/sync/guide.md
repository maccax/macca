# Working on the synchronization

Where to work, how, and how to try it. The ideas behind it are in [design.md](design.md): read it first, it is short.

## Four places

| Place | What it does | Try it without the game |
|---|---|---|
| `crates/macca-sync` | the format: poses (fast lane) and entity messages (reliable lane), shared by everybody | `cargo test -p macca-sync` |
| `server/crates/macca-world` | the world of the server: who owns what, who sees whom, what is refused | in `server`: `cargo test -p macca-world` |
| `server/crates/macca-net` | carries poses between the game and the network | in `server`: `cargo test -p macca-net` |
| `crates/macca-sync-client` | the player's side: reads what the local player does, shows the others | `cargo test -p macca-sync-client` |

Most improvements are in the last one.

## One entry

The bridge only talks to the synchronization through [`entry.rs`](../../crates/macca-sync-client/src/entry.rs): the `Synchronization`
trait. Everything else in the crate is private, so you can rework the inside without touching the bridge.

- `install`: before the game runs.
- `attach`: the player joins a server. From there it works at each frame, and talks through the `Network` it was given.
- `message`, `body_arrived`: what the server sends.
- `network_id`, `entity`, `simulates`, `players`: what scripts ask.

Want to try a very different approach? Write another type that implements `Synchronization`, add it to the list in
[`sync.rs`](../../crates/macca-bridge/src/sync.rs) of the bridge, and choose it with `MACCA_SYNC=<its name>` in the environment of the game.
Build the bridge and choose yours in the settings ([bridge.md](../bridge.md#trying-it)). Both stay in the same program: compare them one after the other.

## Inside `macca-sync-client/src`

| File | Subject |
|---|---|
| `network.rs`, `network/` | the heart: what arrives, what leaves, who is shown, at each frame |
| `births.rs` | who appears first: models to load, then who is created |
| `puppet.rs`, `driver.rs`, `driver/` | a player on foot: stand, walk, run, turn, jump; hidden or see-through (`Opacity`, also in `vehicle.rs`); wet or sweaty by a script (`Moisture`); frozen in place by a script (`Frozen`) |
| `delay.rs`, `steady.rs` | how late others are shown, and how short gaps are hidden |
| `vehicle.rs`, `vehicle/` | the vehicle of another player: steering, braking, getting back in place; the parts a script fitted or removed since it came (`VehicleParts`); frozen by a script (`Frozen`), it only follows its poses |
| `push.rs` | a parked vehicle someone bumps into: who simulates it until it stops (`Push`, then `Release`), and how everyone else's copy catches up with it without a jump (`Glide`) |
| `ride.rs` | my seat in a shared vehicle |
| `signals.rs`, `vehicle_wear.rs` | lights, horn, siren; doors, tires, glass, damage |
| `look.rs`, `held.rs`, `phone.rs` | clothes, hair, tattoos, build and weapon; objects in hand; phone |
| `gaze.rs`, `clips.rs`, `speech.rs`, `air.rs` | where they look, animations of scripts, voice, ladders and parachutes |
| `hurt.rs`, `spared.rs`, `blasts.rs`, `flights.rs` | hits, explosions, what is thrown |
| `doors.rs`, `glass.rs`, `loose.rs` | doors, broken glass, objects of the scenery |
| `objects.rs` | objects placed for all by a script, of the server or of another player: created, moved, attached, hidden, removed |
| `objects/held.rs` | the objects that the scripts of this player hold: what changes is told to the server; handed over without being created again |
| `population.rs`, `suppress.rs` | passers-by and traffic shared between players |
| `population/scripted.rs` | peds and vehicles a script created for every player: asked, numbered or refused, handed from one player to another |
| `recorder.rs`, `mirror.rs`, `vehicle_mirror.rs`, `gesture.rs`, `sprint.rs` | tools to try alone ([below](#try-it)) |

## Add something that others must see

Example: a gesture of the player. Follow `Act` in the code, it goes through the four places.

1. **The format.** Does something close already exist? A short gesture is a new number in `acts` (`macca-sync/src/format.rs`): an older
   program ignores the numbers it does not know. A new message is a new `EntityMessage`: add its size, its reading, its writing and
   its test. Never change the bytes of a message that is already published.
2. **The server.** It receives it (`server/src/sync.rs`), checks it and tells the players around (`macca-world/src/world.rs`). Ask
   yourself what a dishonest player could send, and how often.
3. **The reading.** In `macca-sync-client`, see it on the local player, and send it only when it changes.
4. **The showing.** In `State::apply` (`network.rs`), give it to the puppet. The player may have just arrived: what lasts must also be
   told to those who come later.

## Rules

- Everything that comes from the network may be wrong, late, doubled or missing.
- Nothing waits: a model, a task, a lock. If it is not ready, try again at the next frame.
- The time is the one of the server (`SceneTime`), never the clock of the PC.
- Reading the game goes through the functions of [`contract.rs`](../../crates/macca-game-api/src/contract.rs), never through its memory.
  If one is missing, ask for it ([bridge.md](../bridge.md#asking-the-game-for-something)).
- Vehicles and people are created one at a time, 100 ms apart, because many at once freeze the game, and the game loads their models a
  few at a time. `births.rs` keeps the one line for both: the car of a player, then the players, then the nearest.
- A frame lasts 16 ms for the whole game. With `MACCA_COST=1`, the log says what each part costs: compare before and after.
- What a player sends is counted: 64 kB per second by default, scripts included.

## Try it

**Alone, without a server.** Build the bridge ([bridge.md](../bridge.md#trying-it)), then, in the environment of the game:

| Setting | What it does |
|---|---|
| `MACCA_PUPPET_MIRROR=300` | a puppet next to you copies you, 300 ms late |
| `MACCA_POSE_RECORD=<file>` | records your movements |
| `MACCA_PUPPET_REPLAY=<file>` | plays a recording again; with `MACCA_PUPPET_COUNT=30`, by a crowd |
| `MACCA_VEHICLE_MIRROR=<file>` | the same for a vehicle |

**Alone, with a server.** The server can play a simulated player: `set dev_robot <recording>` in `server.cfg`. It walks, drives, aims,
shoots, plays an animation, takes a vehicle; all its settings are at the top of [`robot.rs`](../../server/src/robot.rs). `dev_robotCount` makes a crowd.

**With somebody else.** Nothing replaces it. One does, the other films; then change places. Try on foot, in a car as driver and as passenger,
and with a poor connection.

## Before you send it

- `cargo test` at the root, then `cargo test --workspace` in `server`.
- Say what you saw in the game, with how many players, and what still goes wrong. A short video helps a lot.
- One subject at a time: a small change is read and accepted faster.
