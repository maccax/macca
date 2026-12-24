---
name: TaskCombatAnimalChargePed
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskCombatAnimalChargePed

Directs an animal to charge another ped.

```lua
TaskCombatAnimalChargePed(ped: Ped, targetPed: Ped): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'animal' charges the player
local function chargeMe(animal)
    TaskCombatAnimalChargePed(animal, PlayerPedId())
end
```
