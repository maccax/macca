---
name: GetShapeTestResultIncludingMaterial
kind: native
category: TASK
status: stable
confidence: verified
---

# GetShapeTestResultIncludingMaterial

Reads the result of a shape test, with the material that was hit: road, grass, wood...

```lua
GetShapeTestResultIncludingMaterial(testHandle: integer): (uint32, integer, vector3, vector3, Hash, Entity)
```

## Parameters

- `testHandle` (integer): The number given by the function that started the test.

## Returns

- `result` (uint32): 2 when the test is over: read the rest only then.
- `hitFlag` (integer): 1 when something was hit.
- `hitOut` (vector3): The point hit.
- `normalOut` (vector3): The direction of the surface.
- `materialOut` (Hash): The hash of the material: [materials.md](../../materials.md) has the 199 of them, for example "ROAD_TARMAC".
- `entityHit` (Entity): The entity hit, or 0.

## Notes

Client only. Checked in game on 21/12/2026: the same point as GetShapeTestResult, with a different material on the road and on the grass. On 25/12/2026, 29 grounds out of 30 (sand, grass, mud) gave the hash of the name of their material. The surface of the water does not stop the ray.

## Example

```lua
local at = GetEntityCoords(PlayerPedId())
local test = StartExpensiveSynchronousShapeTestLosProbe(at, at - vector3(0.0, 0.0, 3.0), 511, PlayerPedId(), 7)
local done, hit, point, normal, material = GetShapeTestResultIncludingMaterial(test)
if done == 2 and hit == 1 then print('material under my feet:', material) end
```

See also: GetShapeTestResult, StartExpensiveSynchronousShapeTestLosProbe
