---
name: GetShapeTestResult
kind: native
category: SHAPETEST
status: experimental
confidence: guess
---

# GetShapeTestResult

Polls a shape test and fills the hit outputs when its result is ready.

```lua
GetShapeTestResult(testHandle: integer, hitOut: out<boolean>, pointOut: out<vector3>, normalOut: out<vector3>, entityOut: out<Entity>, filterHit: boolean): uint32
```

## Parameters

- `testHandle` (integer): Handle returned by a shape-test creation call. Poll it while pending.
- `hitOut` (out<boolean>): Writable 32-bit hit flag. Inspect it after completion.
- `pointOut` (out<vector3>): Writable 16-byte vector for the impact position in world metres. Read after a completed hit.
- `normalOut` (out<vector3>): Writable 16-byte direction vector for the surface normal at impact. Read after a completed hit.
- `entityOut` (out<Entity>): Writable 16-byte reference for the hit entity. An empty result is possible.
- `filterHit` (boolean): True restricts the returned entity by class. False leaves the entity filter off. Observed values (0).

## Returns

Unsigned status code, 0 invalid, 1 pending, 2 completed.

## Notes

Native contract only. Lua cannot supply the required storage. Status 0 means invalid or discarded, 1 pending and 2 completed. Read the hit flag first. On a confirmed hit, the point and normal are copied from the completed result.

## Example

```lua
-- GetShapeTestResult requires writable native storage.
```

See also: StartShapeTestLosProbe, StartExpensiveSynchronousShapeTestLosProbe, StartShapeTestBox
