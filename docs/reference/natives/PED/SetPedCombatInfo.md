---
name: SetPedCombatInfo
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCombatInfo

Applies a registered combat profile to the ped. Unknown profiles are ignored.

```lua
SetPedCombatInfo(ped: Ped, combatProfile: Hash): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `combatProfile` (Hash): How it fights, by its name or its hash: [combat-profiles.md](../../combat-profiles.md) has the list, with their aim and their use of cover, for example "aggressive".

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a guard who goes on the attack
local function fierce(guard)
    SetPedCombatInfo(guard, 'aggressive')
end
```
