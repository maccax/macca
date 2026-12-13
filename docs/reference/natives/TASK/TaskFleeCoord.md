---
name: TaskFleeCoord
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskFleeCoord

Makes the ped flee from a world position.

```lua
TaskFleeCoord(ped: Ped, position: vector3, fleeMode: integer, fleeFlags: int64): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `fleeMode` (integer): Selector for the flee behaviour. Mode meanings are unconfirmed. Observed values include 7, 1, 5, 8.
- `fleeFlags` (int64): 64-bit mask defining options for the flee task. Zero leaves all these bits clear. Observed values include 0, 65792.

## Returns

No return value.

## Notes

Client only.
