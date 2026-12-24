# The bridge and the parts already built

## macca-game.dll

The bridge loads `macca-game.dll` from its own folder, before the game runs, and never unloads it. Everything it can ask is
listed in `crates/macca-game-api/src/contract.rs`; the compiler checks that list on both sides.

- One export, `macca_game() -> *const Offer`: the number of the contract, then each function (name, shape, address).
- The bridge finds each function it needs by its name and its shape (the size of what goes in and comes out). Order does not
  matter: a newer DLL keeps working with an older bridge.
- A few functions are optional (`clips::read_pair`, `skeleton::film_respawn`, `game::presence`): an older DLL without them
  still works, and the bridge falls back on what it had before. Offered with another shape, they are refused like any other.
- **Refused** if the DLL is missing, is another one, speaks another number, or lacks a required function. Nothing is installed, and the
  reason goes to the log and to the launcher.
- What lasts from one pass to the next (`Hold`, `Grip`, `Rail`, `Body`, `Film`) is a number from `*_take`, given back by
  `*_free`. The Rust types do it when they are dropped.
- A Rust panic inside the DLL stops there and answers with nothing.
- Since 0.7.0, a native that fails **inside the game** does not close it: `script::call` returns nothing, `script::faulted` says so once, and the
  script gets an error.

Changing the list here is not enough: the function must exist in the DLL. Ask for it in a "Game function, event or script" issue.

## The data files

`macca-scripts.dll` and `macca-events.dll` hold lists, and touch nothing in the game. Each one has its own list in `contract.rs`
(`scripts_contract`, `events_contract`), its own export (`macca_scripts`, `macca_events`) and its own number.

- **Optional**: missing, or with another number, its functions answer with nothing. The log says it once, and the game goes on.
- The bridge only loads the names written in `crates/macca-bridge/src/game_dll.rs`, from its own folder: never a whole folder.
- A function given by two files is an error when they load, whatever their order.
