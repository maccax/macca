---
name: CanPedInCombatSeeTarget
kind: native
category: PED
status: stable
confidence: strong
---

# CanPedInCombatSeeTarget

Checks whether a ped in combat can see its target.

```lua
CanPedInCombatSeeTarget(ped: Ped, targetPed: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetPed` (Ped): Other ped involved in the operation.

## Returns

true if a ped in combat can see its target, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- does 'enemy', in a fight, see the player?
local function seesMe(enemy)
    return CanPedInCombatSeeTarget(enemy, PlayerPedId())
end
```

See also: RemoveTarget, RegisterTarget
