---
name: SetPedDropsWeaponsWhenDead
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# SetPedDropsWeaponsWhenDead

Adds or clears the chosen bits in the character's weapon-drop policy on death.

```lua
SetPedDropsWeaponsWhenDead(ped: Ped, dropMask: uint32, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `dropMask` (uint32): Bit mask controlling drops on death. Only the low eight bits are stored. Use 0 to 255. The meaning of individual bits is unconfirmed.
- `enabled` (boolean): true enables this policy for the character. false disables it.

## Returns

No return value.

## Notes

Client only.

See also: MakePedDropWeapon, SetAllowAnyWeaponDrop, SetPedDropsInventoryWeapon
