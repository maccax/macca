---
name: GetScriptTaskActionTime
kind: native
category: TASK
status: experimental
confidence: probable
---

# GetScriptTaskActionTime

Returns the action time for a particular script task.

```lua
GetScriptTaskActionTime(ped: Ped, taskIndex: integer): number
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `taskIndex` (integer): Task index to check for this ped.

## Returns

The action time for a particular script task.

## Notes

Client only.
