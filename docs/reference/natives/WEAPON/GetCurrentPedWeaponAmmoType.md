---
name: GetCurrentPedWeaponAmmoType
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# GetCurrentPedWeaponAmmoType

Looks up the ammunition type of a world weapon object in the character’s equipment context.

```lua
GetCurrentPedWeaponAmmoType(ped: Ped, weaponObject: Entity): Hash
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `weaponObject` (Entity): World object representing this weapon. Obtain it from the character’s equipped slot.

## Returns

Ammunition type hash, or 0 if either reference or its configuration is unavailable.

## Notes

Client only.

See also: GetAmmoRecommendedTypeForWeapon, GetCurrentAmmoTypeFromGuid, GetPedAmmoTypeFromWeapon
