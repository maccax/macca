---
name: NavmeshRequestedPathNumWaypoints
kind: native
category: PATH
status: stable
confidence: strong
---

# NavmeshRequestedPathNumWaypoints

Returns the waypoint count for the requested path.

```lua
NavmeshRequestedPathNumWaypoints(path: integer): integer
```

## Parameters

- `path` (integer): Request ID returned by NavmeshRequestPath. Use it within the script that owns the request.

## Returns

Number of waypoints in the requested path.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(NavmeshRequestedPathNumWaypoints(0))
```

See also: NavmeshClearRequestedPath, NavmeshRequestPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex
