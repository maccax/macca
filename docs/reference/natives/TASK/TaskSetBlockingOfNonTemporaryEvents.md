---
name: TaskSetBlockingOfNonTemporaryEvents
kind: native
category: TASK
status: experimental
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

True blocks non-temporary events.
