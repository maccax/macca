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

The number of the path, for the other Navmesh functions. -1 when it is refused.

## Notes

Client only. One request per second, for everything that runs in the game of this player: a closer one gives -1, whoever asks. Eight paths at once. Share the path you received between the characters that go to the same place, then give it back with NavmeshClearRequestedPath. The answer takes 60 to 140 ms. The way of another ped can be asked in the name of the player (measured in game on 24 and 25/12/2026). Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- a path to a place fifty metres ahead
local me = PlayerPedId()
print(NavmeshRequestPath(me, GetEntityCoords(me), GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 50.0, 0.0)), 1))
```

See also: NavmeshClearRequestedPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints
