---
name: TaskFleePedVia
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskFleePedVia

Directs the ped to flee another ped via an intermediate point.

```lua
TaskFleePedVia(ped: Ped, targetPed: Ped, viaPosition: vector3, fleeMode: integer, fleeFlags: int64): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `viaPosition` (vector3): Intermediate world position on the escape route.
- `fleeMode` (integer): Selector for the flee behaviour. Mode meanings are unconfirmed.
- `fleeFlags` (int64): 64-bit mask defining options for the flee task. Zero leaves all these bits clear.

## Returns

No return value.

## Notes

Client only.
