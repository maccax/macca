---
name: TaskFleeCoordWithOptions
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskFleeCoordWithOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Makes a ped flee from a point with additional duration and target options.

```lua
TaskFleeCoordWithOptions(ped: Ped, position: vector3, fleeMode: integer, fleeFlags: int64, distance: number, duration: integer, extraTarget: bytes[16]): void
```

## Parameters

- `ped` (Ped): Ped to flee, or an empty reference when preparing a sequence.
- `position` (vector3): Point to flee from.
- `fleeMode` (integer): Flee mode, seven and eighteen observed.
- `fleeFlags` (int64): Eight-byte flee option mask.
- `distance` (number): Task threshold, minus one observed, unit not confirmed yet.
- `duration` (integer): Flee duration, minus one observed for the default setting.
- `extraTarget` (bytes[16]): Optional sixteen-byte reference, exact role unknown.

## Returns

No return value.

## Notes

Experimental client call.
