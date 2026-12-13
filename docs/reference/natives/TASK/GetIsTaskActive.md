---
name: GetIsTaskActive
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetIsTaskActive

Checks whether the ped is running the specified task.

```lua
GetIsTaskActive(ped: Ped, taskIndex: integer): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `taskIndex` (integer): Task index to check for this ped. Common observed values include 13, 7, 0, 2, 3, 4, 5, 8.

## Returns

true if the ped is running the specified task, otherwise false.

## Notes

Client only. Use a task index from the task system. A script-task status query can use a different identifier.
