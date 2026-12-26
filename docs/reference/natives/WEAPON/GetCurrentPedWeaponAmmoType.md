---
name: GetCurrentPedWeaponAmmoType
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetCurrentPedWeaponAmmoType

Looks up the ammunition type of a world weapon object in the character's equipment context.

```lua
GetCurrentPedWeaponAmmoType(ped: Ped, weaponObject: Entity): Hash
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `weaponObject` (Entity): World object representing this weapon. Obtain it from the character's equipped slot.

## Returns

Ammunition type hash, or 0 when a reference, or its configuration, is not available.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the ammunition of the weapon in hand
local me = PlayerPedId()
print(GetCurrentPedWeaponAmmoType(me, GetCurrentPedWeaponEntityIndex(me, 0)))
```

See also: GetAmmoRecommendedTypeForWeapon, GetCurrentAmmoTypeFromGuid, GetPedAmmoTypeFromWeapon
