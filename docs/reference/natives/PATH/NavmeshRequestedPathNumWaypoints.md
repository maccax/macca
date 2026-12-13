---
name: NavmeshRequestedPathNumWaypoints
kind: native
category: PATH
status: experimental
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

Client only.

See also: NavmeshClearRequestedPath, NavmeshRequestPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex
