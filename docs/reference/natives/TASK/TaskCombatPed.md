---
name: TaskCombatPed
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskCombatPed

Assigns the ped a combat task against another ped.

```lua
TaskCombatPed(ped: Ped, targetPed: Ped, combatFlags: uint32 = 0, secondaryFlags: uint32 = 0): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `targetPed` (Ped): Ped targeted by the first character.
- `combatFlags` (uint32): First task flags. 0 selects the observed baseline. Individual bits are unknown. Default is 0.
- `secondaryFlags` (uint32): Second task flags. 0 selects the observed baseline. Individual bits are unknown. Default is 0.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function startCombat(ped, targetPed)
    TaskCombatPed(ped, targetPed)
end
```

See also: SetPedKeepTask, IsPedInCombat
