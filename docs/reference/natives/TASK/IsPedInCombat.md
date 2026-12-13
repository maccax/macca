---
name: IsPedInCombat
kind: native
category: TASK
status: stable
confidence: verified
---

# IsPedInCombat

Checks whether the ped is in combat with the specified target.

```lua
IsPedInCombat(ped: Ped, targetPed: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `targetPed` (Ped): Ped targeted by the first character.

## Returns

true if the ped is in combat with the specified target, otherwise false.

## Notes

Client only.

## Example

```lua
local function query(ped, targetPed)
    return IsPedInCombat(ped, targetPed)
end
```

See also: TaskCombatPed, GetScriptTaskStatus, CanPedHearTargetPed, GetCurrentTargetForPed, IsPedArmed, IsPedInMeleeCombat
