---
name: GetShapeTestResult
kind: native
category: SHAPETEST
status: stable
confidence: verified
---

# GetShapeTestResult

Polls a shape test and fills the hit outputs when its result is ready.

```lua
GetShapeTestResult(testHandle: integer, filterHit: boolean = false): (uint32, integer, vector3, vector3, Entity)
```

## Parameters

- `testHandle` (integer): Handle returned by a shape-test creation call. Poll it while pending.
- `filterHit` (boolean): Restrict the reported entity by class. The hit is still reported.

## Returns

- `status` (uint32): Unsigned status code, 0 invalid, 1 pending, 2 completed.
- `hit` (integer): 1 for a hit, 0 for a miss. Wait for status 2.
- `point` (vector3): Impact position when hit is 1.
- `normal` (vector3): Surface normal when hit is 1.
- `entityHit` (Entity): Hit entity, possibly zero even on a hit.

## Notes

Client only. Status 0 means invalid or discarded, 1 pending and 2 completed. Read the hit flag first. On a confirmed hit, the point and normal are copied from the completed result. Checked in game on 19/12/2026: a ray from the player hits at the right place, with its normal; the entity hit may stay 0.

## Example

```lua
local status, hit, point, normal, entityHit = GetShapeTestResult(0)
print(status, hit, point, normal, entityHit)
```

See also: StartShapeTestLosProbe, StartExpensiveSynchronousShapeTestLosProbe, StartShapeTestBox
