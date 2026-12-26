---
name: TryStartPedDoorTask
kind: native
category: TASK
status: stable
confidence: strong
---

# TryStartPedDoorTask

Checks for a usable door and can start a related task. Success does not guarantee door movement.

```lua
TryStartPedDoorTask(ped: Ped, doorKey: integer, doorTaskMode: integer): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `doorKey` (integer): Registered ID of the target door.
- `doorTaskMode` (integer): Only a low byte of 1 starts the task. Use 0 to check resolution.

## Returns

True if the door task check succeeded, even if the door remains stationary.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(TryStartPedDoorTask(PlayerPedId(), 0, 0))
```
