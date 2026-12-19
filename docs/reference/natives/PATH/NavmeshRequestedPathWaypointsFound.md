---
name: NavmeshRequestedPathWaypointsFound
kind: native
category: PATH
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(NavmeshRequestedPathWaypointsFound(0))
```

See also: NavmeshClearRequestedPath, NavmeshRequestPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex
