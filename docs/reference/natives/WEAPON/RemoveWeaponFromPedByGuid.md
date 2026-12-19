---
name: RemoveWeaponFromPedByGuid
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# RemoveWeaponFromPedByGuid

Removes a specific weapon instance from a character's inventory.

```lua
RemoveWeaponFromPedByGuid(ped: Ped, guid: in<WeaponGuid>, reasonHash: Hash): integer
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `guid` (in<WeaponGuid>): Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.
- `reasonHash` (Hash): Reason recorded for the inventory removal. Default (0xE4DF46D5) is an observed removal reason.

## Returns

Inventory transaction result. Its numeric codes are unconfirmed.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call.

## Example

```lua
-- RemoveWeaponFromPedByGuid requires typed storage for guid.
```

See also: GetPedWeaponGuidAtAttachPoint, SetCurrentPedWeaponByGuid, GetAmmoInPedWeaponFromGuid
