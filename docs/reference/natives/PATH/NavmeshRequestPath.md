---
name: NavmeshRequestPath
kind: native
category: PATH
status: stable
confidence: strong
---

# NavmeshRequestPath

Requests a navigation path for a ped between two points and returns the request ID.

```lua
NavmeshRequestPath(ped: Ped, start: vector3, destination: vector3, nodeFlags: integer): integer
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `start` (vector3): Starting point in world coordinates.
- `destination` (vector3): Endpoint in world coordinates.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed. Observed examples include 1, 15, 25.

## Returns

ID used to inspect or release the path request.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so. The answer came in about 140 ms, asked in the name of the player for the way of another ped (seen in game on 24/12/2026).

## Example

```lua
-- a path to a place fifty metres ahead
local me = PlayerPedId()
print(NavmeshRequestPath(me, GetEntityCoords(me), GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 50.0, 0.0)), 1))
```

See also: NavmeshClearRequestedPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints
