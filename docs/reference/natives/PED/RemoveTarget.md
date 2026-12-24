---
name: RemoveTarget
kind: native
category: PED
status: stable
confidence: strong
---

# RemoveTarget

Removes a previously registered ped target.

```lua
RemoveTarget(ped: Ped, targetPed: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetPed` (Ped): Other ped involved in the operation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'enemy' forgets the player
local function forgetMe(enemy)
    RemoveTarget(enemy, PlayerPedId())
end
```

See also: CanPedInCombatSeeTarget, RegisterTarget
