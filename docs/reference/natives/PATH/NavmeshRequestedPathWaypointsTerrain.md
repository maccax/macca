---
name: NavmeshRequestedPathWaypointsTerrain
kind: native
category: PATH
status: stable
confidence: strong
---

# NavmeshRequestedPathWaypointsTerrain

Returns a terrain classification code for the requested path's waypoints.

```lua
NavmeshRequestedPathWaypointsTerrain(path: integer): integer
```

## Parameters

- `path` (integer): Path request ID. Use it in the context that created the request.

## Returns

Terrain code for a completed path, or zero when the path result is unavailable.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(NavmeshRequestedPathWaypointsTerrain(0))
```
