---
name: TaskCombatAnimalWarn
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskCombatAnimalWarn

Directs an animal to warn another ped.

```lua
TaskCombatAnimalWarn(ped: Ped, targetPed: Ped, mode: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'animal' warns the player before it attacks
local function warnMe(animal)
    TaskCombatAnimalWarn(animal, PlayerPedId(), 0)
end
```
