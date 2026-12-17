# The bridge

`macca-bridge.dll` runs inside the game. It shows the other players and their vehicles, the F8 console and the web pages, and
gives the Lua layer its access to the game. Its code is here, in `crates/macca-bridge`: change it, build it, try it, without
waiting for anyone.

It never reads the memory of the game itself. It asks `macca-game.dll`, which comes already built.

| | What it does | Where |
|---|---|---|
| `macca-bridge` | **decides**: who to show, where, how to walk, aim, drive | `crates/macca-bridge` |
| `macca-game-api` | the list of everything the bridge can ask, and the types both sides share | `crates/macca-game-api` |
| `macca-game.dll` | **knows the game**: carries out what it is asked | already built |

## Where to look

| In `crates/macca-bridge/src` | |
|---|---|
| `puppets/network.rs` | what arrives from the server, what leaves |
| `puppets/puppet.rs`, `driver.rs` | a player seen by the others: walking, gestures, falls |
| `puppets/vehicle.rs` | their vehicles |
| `puppets/look.rs`, `held.rs`, `gaze.rs`, `phone.rs`, `clips.rs` | clothes and weapon, objects, look, phone, animations |
| `puppets/doors.rs`, `blasts.rs`, `flights.rs`, `glass.rs`, `speech.rs` | doors, explosions, thrown objects, glass, voice |
| `puppets/population.rs` | the passers-by and traffic players share |
| `layer.rs` | what Lua scripts ask the game |
| `overlay/` | the console and the web pages |

## Asking the game for something

Three ways, from the simplest:

1. **A function of the list**: `game::coords(e)`, `game::set_door(v, door, angle)`... All of them are in
   [`contract.rs`](../crates/macca-game-api/src/contract.rs).
2. **Any native, by its name**: no need to wait for us.

   ```rust
   use crate::by_name::{native, real};

   // An entity takes two slots, a vector two, a number one. The last argument: how many slots come back.
   native("SetEntityHeading", &[e[0], e[1], real(1.57)], 0);
   ```

   The names are in [`natives.tsv`](../natives/natives.tsv), the unnamed ones too (`Unnamed_12345`). Arguments are not checked
   here: a wrong count can close the game.
3. **Something no native gives**: open a "Game function" issue. We add it to the next `macca-game.dll`.

Everything of the game is called **from a game script**: register your function with `script::every_turn`. Outside the game,
every call answers with nothing (`None`, 0, an empty list), so tests run without it.

## Trying it

1. `cargo build --release -p macca-bridge` writes `target\release\macca_bridge.dll`.
2. In Macca: Settings > General, under Game: My own bridge > Choose..., and pick that file. Macca takes it again for each session,
   even rebuilt. "Remove" puts back the bridge of Macca.

How Macca goes through your game launcher (not every launcher has been tested yet): [launcher](contracts/launcher.md).

These settings, in the environment of the game, let you try alone:

| Setting | What it does |
|---|---|
| `MACCA_PUPPET_MIRROR=300` | a puppet next to you copies you, 300 ms late, through the whole chain but the network |
| `MACCA_POSE_RECORD=<file>` | records your movements |
| `MACCA_PUPPET_REPLAY=<file>` | plays a recording again |
| `MACCA_PUPPET_COUNT=30` | by that many puppets: what a crowd costs |
| `MACCA_PUPPET_MODEL=<name>` | their model |
| `MACCA_VEHICLE_MIRROR=<file>` | the same for a vehicle |
| `MACCA_COST=1` | in the log, the time spent per part and per native |

The log of each session is in `%LOCALAPPDATA%\MaccaLauncher\logs`.

Try your change with the mirror first, then with two players. In your pull request, say what you tried and what you could not.
