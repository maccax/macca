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

Client only. Use a task index from the task system. A script-task status query can use a different identifier. Seen in game on 23/12/2026: 2 is true while a ped gets out of a vehicle, for longer than GetVehiclePedIsUsing says. The other indexes have no list yet.

## Example

```lua
print(GetIsTaskActive(PlayerPedId(), 0))
```
