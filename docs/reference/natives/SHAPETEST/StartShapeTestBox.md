---
name: StartShapeTestBox
kind: native
category: SHAPETEST
status: stable
confidence: strong
---

# StartShapeTestBox

Returns a handle for an oriented box collision test.

```lua
StartShapeTestBox(position: vector3, dimensions: vector3, rotation: vector3, rotationOrder: integer, traceFlags: integer, ignoreEntity: Entity, optionFlags: integer = 0): integer
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `dimensions` (vector3): Full size along the three box axes in metres. Use nonnegative lengths.
- `rotation` (vector3): Euler angles around the three axes, in degrees.
- `rotationOrder` (integer): Euler rotation order, 0-5. Use the order used to produce the angles. Order 2 occurs with entity rotations. Observed values (2, 0).
- `traceFlags` (integer): Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 probably plants; -1 everything.
- `ignoreEntity` (Entity): Entity excluded from the query, or 0 for no exclusion.
- `optionFlags` (integer): Additional collision query options. The low two bits select the mode (0-3). Higher bits are discarded. Observed values (4).

## Returns

A handle for an oriented box collision test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
print(StartShapeTestBox(GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId()), 0, 0, PlayerPedId(), 0))
```

See also: GetShapeTestResult, StartShapeTestLosProbe, StartExpensiveSynchronousShapeTestLosProbe
