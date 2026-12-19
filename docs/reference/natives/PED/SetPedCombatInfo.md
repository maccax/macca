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
- `combatProfile` (Hash): Registered combat profile name or hash. One known name is "aggressive".

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCombatInfo(PlayerPedId(), combatProfile)
```
