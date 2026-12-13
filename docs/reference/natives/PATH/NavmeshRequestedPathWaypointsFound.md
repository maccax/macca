---
name: NavmeshRequestedPathWaypointsFound
kind: native
category: PATH
status: experimental
confidence: strong
---

# NavmeshRequestedPathWaypointsFound

Reports whether waypoints were found for a path request.

```lua
NavmeshRequestedPathWaypointsFound(path: integer): boolean
```

## Parameters

- `path` (integer): Request ID returned by NavmeshRequestPath. Use it within the script that owns the request.

## Returns

True if waypoints were found for a path request, otherwise false.

## Notes

Client only.

See also: NavmeshClearRequestedPath, NavmeshRequestPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex
