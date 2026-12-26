---
name: SetPedDropsWeaponsWhenDead
kind: native
category: WEAPON
status: stable
confidence: strong
---

# SetPedDropsWeaponsWhenDead

Adds or clears the chosen bits in the character's weapon-drop policy on death.

```lua
SetPedDropsWeaponsWhenDead(ped: Ped, dropMask: uint32, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `dropMask` (uint32): Bit mask controlling drops on death. Only the low eight bits are stored. Use 0-255. The meaning of individual bits is not confirmed yet.
- `enabled` (boolean): true enables this policy for the character. false disables it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedDropsWeaponsWhenDead(PlayerPedId(), 0, true)
```

See also: MakePedDropWeapon, SetAllowAnyWeaponDrop, SetPedDropsInventoryWeapon
