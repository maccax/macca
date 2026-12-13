# Build and test (Windows)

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

## Get Macca

The installer, the server and the built parts are on
[macca-releases](https://github.com/maccax/macca-releases/releases). `Macca.exe` installs everything else by itself.

## Run a server

1. Make a folder and copy the files of `server\template` into it.
2. Copy `server\resources` next to them, as `resources`.
3. `cargo run --release -- --data <folder>`, from `server\`.

`help` in its console lists the commands; `quit` stops it. It only listens to this PC by default. A simulated player can be
switched on with the `dev_robot` settings, described in `server\src\robot.rs`.

## Work on the bridge

What runs inside the game, and how to try it: [bridge.md](bridge.md).

## Something went wrong

`tools\report.ps1 -Data <folder>` writes `macca-report.txt`, to read and then paste in your issue. Nothing is sent.
