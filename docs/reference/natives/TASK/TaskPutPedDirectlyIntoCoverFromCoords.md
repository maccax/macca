---
name: TaskPutPedDirectlyIntoCoverFromCoords
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskPutPedDirectlyIntoCoverFromCoords

Places the ped directly into cover using a set of world positions.

```lua
TaskPutPedDirectlyIntoCoverFromCoords(ped: Ped, coverPosition: vector3, startPosition: vector3, endPosition: vector3, aimPosition: vector3, timeoutMs: integer, modeSwitch: boolean, coverFlags: uint32, optionA: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `coverPosition` (vector3): World position at which cover is sought.
- `startPosition` (vector3): World position at the start of the segment.
- `endPosition` (vector3): World position at the end of the segment.
- `aimPosition` (vector3): World position used for aiming.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `coverFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
