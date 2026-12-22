---
name: GetPlayerDriverSample
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerDriverSample

Gives the last position received of the vehicle a player drives, with the time it was captured.

```lua
GetPlayerDriverSample(playerId: integer|string): Vehicle?, vector3, integer, integer, integer
```

## Parameters

- `playerId` (integer or string): ID of the player on the server.

## Returns

The vehicle, its position, when the driver's game captured it (microseconds of the network clock), the mandate it belongs to, and its number in that mandate. nil when they do not drive, or as for GetPlayerPoseSample.

## Notes

Server only. Two samples of the same mandate give the exact moment a line was crossed.

## Example

```lua
local car, at, time = GetPlayerDriverSample(source)
if car then print(car, at, time) end
```

See also: GetPlayerPoseSample
