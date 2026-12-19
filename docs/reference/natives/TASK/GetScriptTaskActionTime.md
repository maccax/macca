---
name: GetScriptTaskActionTime
kind: native
category: TASK
status: stable
confidence: verified
---

# GetScriptTaskActionTime

Returns the action time of the selected task.

```lua
GetScriptTaskActionTime(ped: Ped, taskIndex: integer): number
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `taskIndex` (integer): Numeric task code. Code 125 is treated as 126.

## Returns

The action time for a particular script task.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptTaskActionTime(PlayerPedId(), 0))
```
