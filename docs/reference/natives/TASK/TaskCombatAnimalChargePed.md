---
name: TaskCombatAnimalChargePed
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskCombatAnimalChargePed

Makes an animal charge another ped, and not leave it alone afterwards.

```lua
TaskCombatAnimalChargePed(ped: Ped, targetPed: Ped): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.

## Returns

No return value.

## Notes

Client only. Tried in game on 24/12/2026: a tiger charges from twenty metres and does not leave its prey.

## Example

```lua
-- 'animal' charges the player
local function chargeMe(animal)
    TaskCombatAnimalChargePed(animal, PlayerPedId())
end
```
