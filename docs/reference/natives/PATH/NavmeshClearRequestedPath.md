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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(NavmeshClearRequestedPath(0))
```

See also: NavmeshRequestPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints
