---
name: SetAllowAnyWeaponDrop
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# SetAllowAnyWeaponDrop

Changes the character’s permission to drop any weapon.

```lua
SetAllowAnyWeaponDrop(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `enabled` (boolean): true enables this policy for the character. false disables it.

## Returns

No return value.

## Notes

Client only.

See also: MakePedDropWeapon, SetPedDropsInventoryWeapon, SetPedDropsWeaponsWhenDead
