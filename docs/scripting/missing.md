# What the Lua layer does not have yet

Calling one of these gives Lua's ordinary error, never a fake result.

| Missing | Note |
|---|---|
| Most natives of the game | only the checked ones can be called: [reference](../reference/README.md) |
| The data of most events of the game | the events arrive; `data` only holds the fields that are understood: [game-events/](../reference/game-events/) |
| `entityCreated`, `entityRemoved` | |
| Peds and objects created by the server | vehicles can be: `CreateVehicle` in a server script |
| `deferrals.presentCard` | `deferrals.update` writes a line on the loading screen |
| PostgreSQL | `Database` speaks to MariaDB and MySQL, and `Sqlite` needs nothing: [databases](lua-api.md#databases). PostgreSQL comes later |
| Keys chosen by the player in `RegisterKeyMapping` | the default key works, on the keyboard, the mouse and the gamepad |
| The mouse wheel and the shapes in the world (`DrawLine`, `DrawSphere`... of `macca-compat.dll`) with `Macca.exe` | they need more from the [launcher](../contracts/bridge-host.md#version-7); nothing happens, without an error |
| Remote web pages (`https://...` in `ui_page`) | a page only loads its own files |
| Functions that only the previous game had | [convert the script](lua-api.md#scripts-written-for-the-previous-game); a few are in `macca-compat.dll` |
| Other languages than Lua | JavaScript lives in web pages |

## Different from what you may expect

| What | How |
|---|---|
| `GetEntityHeading`, `SetEntityHeading` on the client | in radians |
| Natives with an output parameter | their values come after the result: `local found, z = ...` |
| `CreateVehicle`, `CreatePed` | `network` and `mission` have no effect |
| `TriggerLatentClientEvent`, `TriggerLatentServerEvent` | sent like ordinary events |
| A function given to a network event | arrives as `nil` |
| `data_scripts` in a manifest | read, not run |
