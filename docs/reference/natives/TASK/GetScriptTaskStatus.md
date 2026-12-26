---
name: GetScriptTaskStatus
kind: native
category: TASK
status: stable
confidence: strong
---

# GetScriptTaskStatus

Returns the status code for the requested task, with 7 as a fallback.

```lua
GetScriptTaskStatus(ped: Ped, taskId: uint32): integer
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `taskId` (uint32): Game task type to query. 0x15 selects the combat task.

## Returns

The status code for the requested task, with 7 as a fallback.

## Notes

Client only. The task code 0x15 can be checked alongside IsPedInCombat. The complete state enumeration is not confirmed yet.

## Example

```lua
print(GetScriptTaskStatus(PlayerPedId(), 0x15))
```

See also: IsPedInCombat, SetBlockingOfNonTemporaryEvents, IsPedRunningTaskItemInteraction
