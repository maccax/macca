---
name: GetPlayerPoseSample
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerPoseSample

Gives the last position received from a player with the time it was captured, in one read.

```lua
GetPlayerPoseSample(playerId: integer|string): vector3?, integer, integer, integer, boolean
```

## Parameters

- `playerId` (integer or string): ID of the player on the server.

## Returns

The position, when the player's game captured it (microseconds of the network clock), the life it belongs to, its number in that life, and true when they were alive. nil when nothing recent is known, or while the player changes instance.

## Notes

Server only. For a check that must be fair whatever the latency: a mission step, a race. GetEntityCoords is enough for the rest.

## Example

```lua
-- server: is this player really at the checkpoint?
local checkpoints = { vector3(-2036.0, -5684.0, 3.0), vector3(-1850.0, -5500.0, 3.0) }
RegisterNetEvent('race:reached', function(number)
    local at, time, life, sequence, alive = GetPlayerPoseSample(source)
    local gate = checkpoints[number]
    if at and alive and gate and #(at - gate) < 5.0 then print(GetPlayerName(source), number, time) end
end)
```

See also: GetPlayerDriverSample
