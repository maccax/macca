---
name: TaskGoStraightToCoord
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskGoStraightToCoord

Directs the ped to travel straight towards a destination described by a movement record.

```lua
TaskGoStraightToCoord(ped: Ped, movementData: bytes[80]): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `movementData` (bytes[80]): 80-byte block containing a destination, duration, optional reference and alternate direction.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use. The inline record starts with the destination and includes a duration in milliseconds. The example sets the optional target reference and alternative direction to zero.

See also: TaskGoToEntity
