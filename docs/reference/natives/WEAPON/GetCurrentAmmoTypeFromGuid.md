---
name: GetCurrentAmmoTypeFromGuid
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# GetCurrentAmmoTypeFromGuid

Reads the ammunition type selected for one inventory weapon instance.

```lua
GetCurrentAmmoTypeFromGuid(ped: Ped, guid: in<WeaponGuid>): Hash
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `guid` (in<WeaponGuid>): Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.

## Returns

Selected ammunition type hash, or 0 if the lookup fails.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call.

## Example

```lua
-- GetCurrentAmmoTypeFromGuid requires typed storage for guid.
```

See also: GetAmmoRecommendedTypeForWeapon, GetPedAmmoTypeFromWeapon, SetAmmoTypeForPedWeapon
