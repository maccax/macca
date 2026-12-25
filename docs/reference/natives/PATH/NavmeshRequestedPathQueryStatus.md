---
name: NavmeshRequestedPathQueryStatus
kind: native
category: PATH
status: stable
confidence: strong
---

# NavmeshRequestedPathQueryStatus

Returns the status code of an asynchronous path request.

```lua
NavmeshRequestedPathQueryStatus(path: integer): uint32
```

## Parameters

- `path` (integer): Request ID returned by NavmeshRequestPath. Use it within the script that owns the request.

## Returns

2 while the game looks for the path, 1 once it has answered, 0 for a number it does not know.

## Notes

Client only. 1 does not say that there is a way: ask NavmeshRequestedPathWaypointsFound (measured in game on 25/12/2026).

## Example

```lua
-- Wait for the answer of the game, then ask if there is a way.
local function ready(path)
    while NavmeshRequestedPathQueryStatus(path) == 2 do Wait(0) end
    return NavmeshRequestedPathWaypointsFound(path)
end
```

See also: NavmeshClearRequestedPath, NavmeshRequestPath, NavmeshRequestedPathWaypointByIndex, NavmeshRequestedPathNumWaypoints
