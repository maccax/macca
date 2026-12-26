---
name: TaskPutPedDirectlyIntoCover
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskPutPedDirectlyIntoCover

Requests cover at the given position. The coverId argument identifies a cover point. Use zero to omit it.

```lua
TaskPutPedDirectlyIntoCover(ped: Ped, coverPosition: vector3, timeoutMs: integer, optionA: boolean, coverId: integer, coverOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `coverPosition` (vector3): World position at which cover is sought.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `coverId` (integer): The identifier of a cover point; 0: none.
- `coverOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskPutPedDirectlyIntoCover(ped, coverPosition, timeoutMs, optionA, coverId, coverOption)
```
