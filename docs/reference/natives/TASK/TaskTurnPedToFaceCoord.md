---
name: TaskTurnPedToFaceCoord
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskTurnPedToFaceCoord

Turns the ped to face a world position.

```lua
TaskTurnPedToFaceCoord(ped: Ped, position: vector3, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include 0, 3000.

## Returns

No return value.

## Notes

Client only.
