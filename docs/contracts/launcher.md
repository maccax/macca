# Macca and your game launcher

Macca does not start the game itself: it goes through **the launcher you already use**.

**Back up your saves before your first try.** Macca does not know where your launcher keeps them, and does not protect them.

> **Not every launcher has been tested yet.**
> Macca is tested in game by our team. How it adapts to the different launchers available has not been checked on each of them: yours may
> work at once, or need some fixes. **Your tries help us**: [tell us on GitHub](https://github.com/maccax/macca/issues/new), whether they work or not.

## Before you try

- **Your antivirus may react**: a program that enters another one looks suspicious. Do not turn it off; tell us which one it is and what it
  said.
- **Play in a window or borderless.** In exclusive full screen, the console and the pages would stay behind the game.
- **Your gamepad stays with the game**, even when the console is open.
- If Macca does not recognize the game in your launcher, it says so at the end, and nothing was changed.

## The usual way: show Macca your launcher

1. In Macca: at the first launch, or later in Settings > General, under Game: Add a game launcher > Choose...
2. Pick its program, the one you usually open. In the list, it then reads "Multiplayer, maybe not tested with it yet".
3. Join a server. Macca opens your launcher; start the game as usual.

Its author has nothing to change. Macca puts its bridge into the launcher, waits for the game, then shows the console and the pages in
a transparent window above it.

**To help us**, [open a report](https://github.com/maccax/macca/issues/new) with: the name and version of your launcher, what you saw, and the file `attach.log` from
`%LOCALAPPDATA%\MaccaLauncher\logs`. Read it first: it contains paths of your PC.

## For the author of a launcher: going further

This is optional. Your launcher can load the bridge itself: the console is then drawn in the picture of the game, even in full screen, and
you decide what the game receives. It is more solid.

### 1. Provide a sheet

A small file, `macca-launcher.toml`, next to your program. Macca takes it by itself when someone chooses that program.

```toml
format = 1
id = "my-launcher"
name = "My launcher"
exe = "my-launcher.exe"     # the program next to this sheet
args = ["--play"]           # what to tell it to start a session
bridge = "self"             # it loads the bridge itself; "inject": Macca puts it in
launch_contract = 2

# Optional
game = "dev"                # the version of the game it starts, as a server says it (server_gameVersion)
data_dir = 'C:\...\data'    # its data: copied aside before each multiplayer session
env = { NAME = "value" }    # settings to pass to it
```

With `game`, Macca picks the right launcher for a server, or tells the player that none of them has its version. When the player moves to a
server that plays another version from inside the game, the game closes by itself and Macca starts the launcher that has it. Without it, Macca
starts the launcher the player chose, and the server refuses another version.

A sheet can only start the program next to it. With `bridge = "self"`, the game must run in the process Macca started.

### 2. Read what Macca gives it

| Variable | Value |
|---|---|
| `MACCA_CONTRACT` | `2` |
| `MACCA_MODE` | `story` or `multiplayer` |
| `MACCA_BRIDGE` | in multiplayer: the full path of `macca-bridge.dll`, to load |
| `MACCA_DATA_DIR` | in multiplayer, if the sheet has a `data_dir`: the folder of data to use for this session |
| `MACCA_FILES_DIR` | in multiplayer, optional: the folder the player chose for the files of the servers, a full path. The bridge uses the usual place (`%LOCALAPPDATA%\macca\objects`) when this one does not open or cannot be written, such as an unplugged drive, and the player joins all the same |
| `MACCA_POPULATION` | in multiplayer: `off`, the server decides about passers-by and traffic |
| `MACCA_LANGUAGE` | in multiplayer: the language the player chose in Macca (`fr`, `zh-Hans`). The bridge writes its texts in it, or in English, and tells it to the server |

The bridge reads the rest by itself: the address of the server, its key, where to write its log. In `story` mode there is nothing
to load.

### 3. Load the bridge and lend it a few functions

Before the game runs, load `macca-bridge.dll` and call `macca_bridge_start`: see [bridge-host](bridge-host.md).

## What this page does not say

Where to find a game, or how to make it start: that is between the launcher and the person who uses it. Macca provides none.
