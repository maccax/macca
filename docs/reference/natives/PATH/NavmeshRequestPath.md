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

Client only. Eight paths at once, for everything that runs in the game of this player: the ninth gives -1, whoever asks. Read the answer, then give the path back with NavmeshClearRequestedPath, or its place stays taken. An answer takes 80 to 340 ms: about eleven paths per second in all. Characters that go to the same place can share one. The way of another ped can be asked in the name of the player (measured in game on 24 and 25/12/2026). Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- The way to a place fifty metres ahead, corner by corner.
CreateThread(function()
    local me = PlayerPedId()
    local path = NavmeshRequestPath(me, GetEntityCoords(me), GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 50.0, 0.0)), 1)
    if path == -1 then return end -- eight at once: try again a little later
    while NavmeshRequestedPathQueryStatus(path) == 2 do Wait(0) end
    if NavmeshRequestedPathWaypointsFound(path) then
        for i = 0, NavmeshRequestedPathNumWaypoints(path) - 1 do print(NavmeshRequestedPathWaypointByIndex(path, i)) end
    end
    NavmeshClearRequestedPath(path)
end)
```

See also: NavmeshClearRequestedPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints
