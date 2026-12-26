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

Client only. It gives back one of the eight paths of the game: until then, its place stays taken, even once the answer is read.

## Example

```lua
print(NavmeshClearRequestedPath(0))
```

See also: NavmeshRequestPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints
