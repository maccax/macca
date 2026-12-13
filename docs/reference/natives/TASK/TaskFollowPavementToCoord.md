---
name: TaskFollowPavementToCoord
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskFollowPavementToCoord

Assigns pavement navigation using an inline movement record.

```lua
TaskFollowPavementToCoord(ped: Ped, pavementData: bytes[32]): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `pavementData` (bytes[32]): Inline 32-byte record. Field meanings and initialisation requirements are only partly known.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use. The sample uses a 32-byte record for a short walking task. The record begins with a position and contains an integer duration. Zero and values below −1 are rejected.
