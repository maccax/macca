---
name: GetAmmoInPedWeaponFromGuid
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# GetAmmoInPedWeaponFromGuid

Reads the ammunition count associated with a weapon instance.

```lua
GetAmmoInPedWeaponFromGuid(ped: Ped, guid: in<WeaponGuid>): integer
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `guid` (in<WeaponGuid>): Identifier of one weapon instance in this character’s inventory. Pass the four words obtained for that instance.

## Returns

Round count. Equipped and stowed instances can use different counters, including the reserve for a stowed weapon.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call.

## Example

```lua
-- GetAmmoInPedWeaponFromGuid requires typed storage for guid.
```

See also: GetPedWeaponGuidAtAttachPoint, RemoveWeaponFromPedByGuid, SetCurrentPedWeaponByGuid
