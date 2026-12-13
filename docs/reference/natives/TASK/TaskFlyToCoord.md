---
name: TaskFlyToCoord
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskFlyToCoord

Directs a flying ped towards a position.

```lua
TaskFlyToCoord(ped: Ped, speed: number, destination: vector3, optionA: boolean, modeSwitch: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.
- `destination` (vector3): World position to reach, in x, y, z order.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
