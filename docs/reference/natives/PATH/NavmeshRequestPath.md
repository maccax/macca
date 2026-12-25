---
name: NavmeshRequestPath
kind: native
category: PATH
status: stable
confidence: verified
---

# NavmeshRequestPath

Requests a navigation path for a ped between two points and returns the request ID.

```lua
NavmeshRequestPath(ped: Ped, start: vector3, destination: vector3, nodeFlags: integer): integer
```

## Parameters

- `ped` (Ped): Who the path is for.
- `start` (vector3): Starting point in world coordinates.
- `destination` (vector3): Endpoint in world coordinates.
- `nodeFlags` (integer): What the path may ask of the character. 1: on foot only, with nothing to climb. 0: it may go over a wall, for a character who can climb. The other bits (2, 4, 8, 16) changed nothing in our tests.

## Returns

The number of the path, for the other Navmesh functions. -1 when it is refused.

## Notes

Client only. Eight paths at once, for everything that runs in the game of this player: the ninth gives -1, whoever asks. Read the answer, then give the path back with NavmeshClearRequestedPath, or its place stays taken. An answer takes 80 to 340 ms: eleven to twenty-four paths per second in all, the most for ways under 48 metres. Characters that go to the same place can share one. The way of another ped can be asked in the name of the player. With 1, a yard closed by a wall gives no path at all; with 0, it gives one that goes over the wall, and the character has to climb it. A path does not know every object in its way: of 647 ways on foot, 24 had a stretch that went through one, at two spots mostly, and 12 went through a door of the game that was closed. Declare what never moves with AddNavmeshBlockingObject. All of this was measured in game on 24 and 25/12/2026. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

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

See also: NavmeshClearRequestedPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints, AddNavmeshBlockingObject, NavmeshRequestedPathWaypointsTerrain
