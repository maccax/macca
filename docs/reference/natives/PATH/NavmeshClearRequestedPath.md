---
name: NavmeshClearRequestedPath
kind: native
category: PATH
status: stable
confidence: strong
---

# NavmeshClearRequestedPath

Clears a navigation path previously requested by the script and reports the result.

```lua
NavmeshClearRequestedPath(path: integer): boolean
```

## Parameters

- `path` (integer): Request ID returned by NavmeshRequestPath. Use it within the script that owns the request.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only. It frees one of the eight paths of the game. It does not let the next request come sooner: one per second (measured in game on 25/12/2026).

## Example

```lua
print(NavmeshClearRequestedPath(0))
```

See also: NavmeshRequestPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints
