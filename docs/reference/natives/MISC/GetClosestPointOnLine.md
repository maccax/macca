---
name: GetClosestPointOnLine
kind: native
category: MISC
status: stable
confidence: verified
---

# GetClosestPointOnLine

Projects a point onto a line. The switch limits the projection to the segment between the two endpoints.

```lua
GetClosestPointOnLine(point: vector3, lineStart: vector3, lineEnd: vector3, clampToSegment: boolean): vector3
```

## Parameters

- `point` (vector3): World-space location as x, y and z in world distance units.
- `lineStart` (vector3): Starting point in world coordinates.
- `lineEnd` (vector3): Endpoint in world coordinates.
- `clampToSegment` (boolean): True clamps to either endpoint outside the segment. False permits projection beyond the endpoints. Observed examples include true.

## Returns

A three-component position in world coordinates.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- how far is the player from a finish line?
local from, to = vector3(-2031.6, -5680.0, 3.0), vector3(-2021.6, -5680.0, 3.0)
local at = GetEntityCoords(PlayerPedId())
print(#(at - GetClosestPointOnLine(at, from, to, true)), 'metres')
```
