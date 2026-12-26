---
name: TryStartPedDoorTask
kind: native
category: TASK
status: experimental
confidence: strong
---

# TryStartPedDoorTask

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks for a usable door and can start a related task. Success does not guarantee door movement.

```lua
TryStartPedDoorTask(ped: Ped, doorKey: integer, doorTaskMode: integer): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `doorKey` (integer): Registered ID of the target door.
- `doorTaskMode` (integer): Only a low byte of 1 starts the task. Use 0 to check resolution.

## Returns

Checks for a usable door and can start a related task. Success does not guarantee door movement.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryStartPedDoorTask(ped, doorKey, doorTaskMode)
```
