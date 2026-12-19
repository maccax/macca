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
StartShapeTestLosProbe(startPoint: vector3, endPoint: vector3, traceFlags: integer, ignoreEntity: Entity, optionFlags: integer): integer
```

## Parameters

- `startPoint` (vector3): World coordinates of the start of the segment, in metres.
- `endPoint` (vector3): World coordinates of the end of the segment, in metres.
- `traceFlags` (integer): Bitmask selecting collision classes to include. The complete class mapping is unconfirmed. Observed values (1, 17, 257).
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
