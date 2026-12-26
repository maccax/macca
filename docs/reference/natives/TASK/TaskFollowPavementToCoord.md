---
name: TaskFollowPavementToCoord
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskFollowPavementToCoord

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Assigns pavement navigation using an inline movement record.

```lua
TaskFollowPavementToCoord(ped: Ped, pavementData: bytes[32]): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `pavementData` (bytes[32]): 32-byte block containing a destination and a positive timeout or -1.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use. The sample uses a 32-byte record for a short walking task. The record begins with a position and contains an integer duration. Zero and values below -1 are rejected.
