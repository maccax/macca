---
name: NavmeshRequestedPathWaypointsFound
kind: native
category: PATH
status: stable
confidence: verified
---

# NavmeshRequestedPathWaypointsFound

Says whether a way was found, once the answer has come.

```lua
NavmeshRequestedPathWaypointsFound(path: integer): boolean
```

## Parameters

- `path` (integer): The number that NavmeshRequestPath gave.

## Returns

True when there is a way, false when there is none.

## Notes

Client only. False for a yard closed by a wall when the path is asked on foot only (nodeFlags 1 in NavmeshRequestPath); measured in game on 25/12/2026.

## Example

```lua
print(NavmeshRequestedPathWaypointsFound(0))
```

See also: NavmeshClearRequestedPath, NavmeshRequestPath, NavmeshRequestedPathQueryStatus, NavmeshRequestedPathWaypointByIndex
