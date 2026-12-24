---
name: TaskFleePed
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskFleePed

Makes the ped flee from another ped.

```lua
TaskFleePed(ped: Ped, targetPed: Ped, fleeMode: integer, fleeFlags: int64): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `fleeMode` (integer): Selector for the flee behaviour. Mode meanings are unconfirmed. Common observed values include 8, 5, 0, 1, 17, 2, 4, 13.
- `fleeFlags` (int64): 64-bit mask defining options for the flee task. Zero leaves all these bits clear. Observed values include 0, 1114640, 8448, 16640, 2097408.

## Returns

No return value.

## Notes

Client only. Mode and flags are separate. Preserve all bits of the flag word when reusing a configuration. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'ped' runs away from the player
local function fleeMe(ped)
    TaskFleePed(ped, PlayerPedId(), 0, 0)
end
```
