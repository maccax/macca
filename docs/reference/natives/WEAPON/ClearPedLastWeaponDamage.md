---
name: ClearPedLastWeaponDamage
kind: native
category: WEAPON
status: stable
confidence: strong
---

# ClearPedLastWeaponDamage

Clears the character's last recorded weapon damage.

```lua
ClearPedLastWeaponDamage(ped: Ped): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedLastWeaponDamage(PlayerPedId())
```

See also: IsEntityBeingDamagedByFire
