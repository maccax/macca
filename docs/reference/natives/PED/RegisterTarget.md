---
name: RegisterTarget
kind: native
category: PED
status: stable
confidence: verified
---

# RegisterTarget

Registers another ped as a target.

```lua
RegisterTarget(ped: Ped, targetPed: Ped, targetOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetPed` (Ped): Other ped involved in the operation.
- `targetOption` (boolean): Additional target switch. The effect of each state is unresolved. Observed values include false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the player becomes a target for 'enemy'
local function targetMe(enemy)
    RegisterTarget(enemy, PlayerPedId())
end
```

See also: CanPedInCombatSeeTarget, RemoveTarget
