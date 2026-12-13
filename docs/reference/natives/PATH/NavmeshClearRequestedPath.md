---
name: NavmeshClearRequestedPath
kind: native
category: PATH
status: experimental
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

Client only.

See also: NavmeshRequestPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints
