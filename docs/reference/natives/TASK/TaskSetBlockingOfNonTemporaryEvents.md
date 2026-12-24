---
name: TaskSetBlockingOfNonTemporaryEvents
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskSetBlockingOfNonTemporaryEvents

Gives the ped a task that blocks ambient events. It is a task like any other: the next task replaces it, and the block goes with it. To keep a ped on its script, use SetBlockingOfNonTemporaryEvents.

```lua
TaskSetBlockingOfNonTemporaryEvents(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped that receives the task.
- `enabled` (boolean): true ignores ambient events while the task runs, false lets them through.

## Returns

No return value.

## Notes

Client only. Tried in game on 24/12/2026: once another task is given, GetBlockingOfNonTemporaryEvents returns false.

## Example

```lua
TaskSetBlockingOfNonTemporaryEvents(PlayerPedId(), true)
```

See also: SetBlockingOfNonTemporaryEvents, GetBlockingOfNonTemporaryEvents
