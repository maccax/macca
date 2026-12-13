---
name: GetWeaponObjectFromPed
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# GetWeaponObjectFromPed

Obtains a world weapon object from the character’s primary weapon slot.

```lua
GetWeaponObjectFromPed(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

Weapon object handle, or 0 if no object can be produced.

## Notes

Client only. Obtaining the object can change its world state.

See also: GetCurrentPedWeaponEntityIndex
