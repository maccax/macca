# macca-spawn

Spawns the player, like a spawn manager: a point drawn among those of `bootstrap/sh_main.lua` (or the one a resource asks
for), the ground loaded under them, the chosen character, then the `playerSpawned` event.

In multiplayer, the game no longer places the player: the server does, under its loading screen if it has one
(`loadscreen` in a manifest), which closes on `playerSpawned`.

| | |
|---|---|
| Setting (`config_cl.cfg`) | `setr spawn_auto 0`: no spawn on arrival, another resource calls `spawnPlayer`. On by default. |
| `bootstrap/sh_main.lua` | `Config.SpawnPoints` (`x`, `y`, `z` in meters, `heading` in degrees), `Config.Model` (the character; `nil` keeps the game's), `Config.WatchMs` (15 s: a player the game moves elsewhere is sent back to the point) |
| Client exports | `setAutoSpawn(bool)`, `spawnPlayer(point, callback)`, `addSpawnPoint(point)` (returns its rank), `removeSpawnPoint(rank)` |

```lua
exports['macca-spawn']:setAutoSpawn(false)
exports['macca-spawn']:spawnPlayer({ x = -2149.97, y = -5650.77, z = 5.84, heading = 90.0, model = 'player_story000_01' }, function(spawn)
    print('spawned')
end)
AddEventHandler('playerSpawned', function(spawn) end)
```
