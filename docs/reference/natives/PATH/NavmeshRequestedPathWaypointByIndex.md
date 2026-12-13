---
name: NavmeshRequestedPathWaypointByIndex
kind: native
category: PATH
status: experimental
confidence: strong
---

# NavmeshRequestedPathWaypointByIndex

Returns the world position of an indexed waypoint on the requested path.

```lua
NavmeshRequestedPathWaypointByIndex(path: integer, waypointIndex: integer): vector3
```

## Parameters

- `path` (integer): Request ID returned by NavmeshRequestPath. Use it within the script that owns the request.
- `waypointIndex` (integer): Waypoint index. Use indices from zero to one less than the waypoint count.

## Returns

A three-component position in world coordinates.

## Notes

Client only.

See also: NavmeshClearRequestedPath, NavmeshRequestPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathNumWaypoints
