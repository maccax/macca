---
name: TaskSetBlockingOfNonTemporaryEvents
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskSetBlockingOfNonTemporaryEvents

Assigns a task that changes ambient-event blocking for the ped.

```lua
TaskSetBlockingOfNonTemporaryEvents(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `enabled` (boolean): True enables the described behavior, false clears it.

## Returns

No return value.

## Notes

Client only. True blocks non-temporary events. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskSetBlockingOfNonTemporaryEvents(PlayerPedId(), true)
```
