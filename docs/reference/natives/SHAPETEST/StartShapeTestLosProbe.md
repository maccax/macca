---
name: StartShapeTestLosProbe
kind: native
category: SHAPETEST
status: stable
confidence: strong
---

# StartShapeTestLosProbe

Returns a handle for the line-of-sight shape test between the two points.

```lua
StartShapeTestLosProbe(startPoint: vector3, endPoint: vector3, traceFlags: integer, ignoreEntity: Entity, optionFlags: integer = 0): integer
```

## Parameters

- `startPoint` (vector3): World coordinates of the start of the segment, in metres.
- `endPoint` (vector3): World coordinates of the end of the segment, in metres.
- `traceFlags` (integer): Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 probably plants; -1 everything.
- `ignoreEntity` (Entity): Entity excluded from the query, or 0 for no exclusion.
- `optionFlags` (integer): Additional collision query options. The low two bits select the mode (0-3). Higher bits are discarded. Observed values (7).

## Returns

A handle for the line-of-sight shape test between the two points.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(StartShapeTestLosProbe(GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId()), 0, PlayerPedId(), 0))
```

See also: GetShapeTestResult, StartExpensiveSynchronousShapeTestLosProbe, StartShapeTestBox
