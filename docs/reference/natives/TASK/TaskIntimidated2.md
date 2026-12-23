---
name: TaskIntimidated2
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskIntimidated2

Requests an intimidation response involving another ped.

```lua
TaskIntimidated2(ped: Ped, targetPed: Ped, mode: integer, optionA: boolean = false, optionB: boolean = false, optionC: boolean = false, optionD: boolean = false, optionE: boolean = false): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionC` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionD` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionE` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

true when the operation reports success, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(TaskIntimidated2(PlayerPedId(), PlayerPedId(), 0, true, true, true, true, true))
```
