---
name: TaskGoStraightToCoord
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskGoStraightToCoord

Directs the ped to travel straight towards a destination described by a movement record.

```lua
TaskGoStraightToCoord(ped: Ped, movementData: bytes[80]): void
```

## Parameters

- `ped` (Ped): Character receiving the order.
- `movementData` (bytes[80]): Where and how, from the start: x, y, z as float32, 4 zero bytes, the speed as float32 (1.0 walks, 2.0 runs), the time limit in milliseconds as int32 (-1: none), 4 zero bytes, how close is close enough as float32, the heading at the end in radians as float32 (40000.0: any); the rest is zero.

## Returns

No return value.

## Notes

Client only. Seen in game on 20/12/2026.

## Example

```lua
local data = string.pack('<fffI4fi4I4ff', 120.0, -40.0, 8.0, 0, 1.0, 10000, 0, 0.5, 40000.0) .. string.rep('\0', 44)
TaskGoStraightToCoord(PlayerPedId(), data)
```

See also: TaskGoToEntity
