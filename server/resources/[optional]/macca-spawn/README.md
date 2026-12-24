# macca-spawn

Spawns the player, like a spawn manager: a point drawn among those of `bootstrap/sh_main.lua` (or the one a resource asks
for), the ground loaded under them, the chosen character, then the `playerSpawned` event.

Optional: it is not started by default (`resources\[optional]`). Without it, the player arrives where their game puts
them and the bridge closes the loading screen. To use it: `ensure macca-spawn` in `server.cfg`, and `setr spawn_auto 1`
for the automatic spawn.

| | |
|---|---|
| Setting (`config_cl.cfg`) | `setr spawn_auto 1`: spawn on arrival. Off by default: a resource calls `spawnPlayer`. |
| `bootstrap/sh_main.lua` | `Config.SpawnPoints` (`x`, `y`, `z` in meters, `heading` in degrees), `Config.Model` (the character; `nil` keeps the game's), `Config.WatchMs` (15 s: a player the game moves elsewhere is sent back to the point), `Config.CameraWaitMs` (30 s at most: while the camera stays where the save left it, the player is placed again every second) |
| Client exports | `setAutoSpawn(bool)`, `spawnPlayer(point, callback)`, `addSpawnPoint(point)` (returns its rank), `removeSpawnPoint(rank)` |

```lua
exports['macca-spawn']:setAutoSpawn(false)
exports['macca-spawn']:spawnPlayer({ x = -2149.97, y = -5650.77, z = 5.84, heading = 90.0, model = 'player_story000_01' }, function(spawn)
    print('spawned')
end)
AddEventHandler('playerSpawned', function(spawn) end)
```

Its texts are in English and French (`locales/`, one file for each language): a player reads the language of their launcher, the console of the server
follows [`server_locale`](https://github.com/maccax/macca/blob/main/docs/reference/convars/server_locale.md).
