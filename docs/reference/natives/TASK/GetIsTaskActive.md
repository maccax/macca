---
name: GetIsTaskActive
kind: native
category: TASK
status: stable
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

Client only. Use a task index from the task system. A script-task status query can use a different identifier. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetIsTaskActive(PlayerPedId(), 0))
```
