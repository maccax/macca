---
name: SetPedKeepTask
kind: native
category: TASK
status: stable
confidence: verified
---

# SetPedKeepTask

Controls whether the ped keeps the assigned task after its script ends.

```lua
SetPedKeepTask(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetPedKeepTask(PlayerPedId(), true)
```

See also: SetBlockingOfNonTemporaryEvents, TaskCombatPed
