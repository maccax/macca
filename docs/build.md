# Build and test

Macca is built on Windows. The server alone also builds on [Linux](#the-server-on-linux).

## On Windows

You need [Git](https://git-scm.com), [Rust](https://rustup.rs) and the C++ build tools of Visual Studio.

```
powershell -ExecutionPolicy Bypass -File tools\setup.ps1
cargo test
cd server
cargo test --workspace
```

`tools\setup.ps1` downloads the parts that come already built into `sdk\`. Run it again when `sdk.json` changes. They are
only for building and testing Macca: never share them.

A few tests measure time. On a busy PC one of them may fail: run it again alone before looking for a bug, or set
`MACCA_TEST_SLOW=10` to give them more time.

`macca-compat.dll` is optional ([its contract](contracts/compat.md)): `cargo build --release -p macca-compat`, then copy
`target\release\macca_compat.dll` next to the bridge as `macca-compat.dll`. The tests do not need it.

## The server on Linux

You need Git, [Rust](https://rustup.rs) and a C and C++ compiler (`sudo apt install git build-essential` on Debian and
Ubuntu). Nothing to download with `tools/setup.ps1` to build and test: without it, the server only knows a few models.

```
cd server
cargo test --workspace --exclude macca-net
cargo run --release -- --data <folder>
```

`server/package/linux/package.sh <program> <folder>` makes the archive people download.

The game, the bridge, the launcher and `macca-net` (the network program of the player) only run on Windows.

## Get Macca

The installer, the server and the built parts are on
[macca-releases](https://github.com/maccax/macca-releases/releases). `Macca.exe` installs everything else by itself.
For a Linux server, take `macca-server-<version>-linux-x64.tar.gz`: its `README.txt` says how to install, update and run it.

## Run a server

1. Make a folder and copy the files of `server\template` into it.
2. Copy `server\resources` next to them, as `resources`.
3. `cargo run --release -- --data <folder>`, from `server\`.

`help` in its console lists the commands; `quit` stops it. It only listens to this PC by default. A simulated player can be
switched on with the `dev_robot` settings, described in `server\src\robot.rs`.

At start, then every six hours, the server reads the signed list of versions that Macca publishes with its files. If its own version, or the version
of the game it asks for (`server_gameVersion`), is retired, new players are refused with the reason, and the log says what to do. Without
Internet nothing changes.

## Work on the web console

The page is in `apps/server-console`: Svelte and TypeScript. You need [Node.js](https://nodejs.org), 20.12 or newer.

```
cd apps/server-console
npm ci
npm run check
npm run build
```

`npm run build` writes the page in `server/crates/macca-console/page`: the server carries it inside its program, so commit both.
A test of the server refuses a page older than its source.

`npm run demo` makes `dist-demo/console.html`, the same page with a server that does not exist: open it with a double-click, no
server needed. What the page and the server tell each other: [contracts/console.md](contracts/console.md).

## Work on the bridge

What runs inside the game, and how to try it: [bridge.md](bridge.md).

## Something went wrong

`tools\report.ps1 -Data <folder>` (on Linux, `bash tools/report.sh <folder>`) writes `macca-report.txt`, to read and then paste in your issue. Nothing is sent.
