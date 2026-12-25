---
name: NavmeshRequestedPathWaypointsTerrain
kind: native
category: PATH
status: stable
confidence: verified
---

# NavmeshRequestedPathWaypointsTerrain

Returns a number about the ground of the path.

```lua
NavmeshRequestedPathWaypointsTerrain(path: integer): integer
```

## Parameters

- `path` (integer): The number that NavmeshRequestPath gave.

## Returns

1 for each path found so far; 0 when there was none.

## Notes

Client only. It does not say that the character has to climb: 1 the same for a path along a street and for one that goes over a wall. To avoid walls, ask for the path on foot only (nodeFlags 1 in NavmeshRequestPath). Measured in game on 25/12/2026, on paved ground; grass, sand and water have not been tried.

## Example

```lua
print(NavmeshRequestedPathWaypointsTerrain(0))
```

See also: NavmeshRequestPath, NavmeshRequestedPathWaypointsFound
