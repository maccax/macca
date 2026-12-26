# What the Lua layer does not have yet

Calling one of these gives Lua's ordinary error, never a fake result.

| Missing | Note |
|---|---|
| Most natives of the game | only the checked ones can be called: [reference](../reference/README.md) |
| The data of most events of the game | the events arrive; `data` only holds the fields that are understood: [game-events/](../reference/game-events/) |
| `deferrals.presentCard` | `deferrals.update` writes a line in the launcher, or on the loading screen |
| The mouse wheel and the shapes in the world (`DrawLine`, `DrawSphere`... of `macca-compat.dll`) with `Macca.exe` | they need more from the [launcher](../contracts/bridge-host.md#version-7); nothing happens, without an error |
| Remote web pages (`https://...` in `ui_page`) | a page [reads the Internet](lua-api.md#reading-the-internet), and shows a site in a frame |
| Functions that only the previous game had | [convert the script](lua-api.md#scripts-written-for-the-previous-game); a few are in `macca-compat.dll` |
| `package`, `package.loaded` | [`require`](lua-api.md#a-script-in-several-files) loads the files of a resource, not the libraries of the machine |
| A Scaleform movie | this game has no native for scripts to show one: a [page](lua-api.md#11-web-interface-nui) of your own does it |
| Other languages (C#) | Lua and [JavaScript](javascript.md) only. In JavaScript: no `import` or `require` between files (bundle them), no `fetch` on the client, no Node modules |

## Different from what you may expect

| What | How |
|---|---|
| Natives with an output parameter | their values come after the result: `local found, z = ...` |
| `CreateVehicle`, `CreatePed`, `CreateObject` | `network` shows it to every player since Macca 0.4.9, `mission` has no effect |
| A function given to a network event | arrives as `nil` |
| `data_scripts` in a manifest | read, not run |
