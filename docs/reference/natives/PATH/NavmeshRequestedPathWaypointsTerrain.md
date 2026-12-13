---
name: NavmeshRequestedPathWaypointsTerrain
kind: native
category: PATH
status: experimental
confidence: probable
---

# NavmeshRequestedPathWaypointsTerrain

Returns a terrain classification code for the requested path's waypoints.

```lua
NavmeshRequestedPathWaypointsTerrain(path: integer): integer
```

## Parameters

- `path` (integer): Request ID returned by NavmeshRequestPath. Use it within the script that owns the request.

## Returns

Terrain code for a completed path, or zero when the path result is unavailable.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
