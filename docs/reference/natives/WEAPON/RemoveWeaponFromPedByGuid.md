---
name: RemoveWeaponFromPedByGuid
kind: native
category: WEAPON
status: stable
confidence: verified
---

# RemoveWeaponFromPedByGuid

Removes a specific weapon instance from a character's inventory.

```lua
RemoveWeaponFromPedByGuid(ped: Ped, guid: bytes[16], reasonHash: Hash = 0xE4DF46D5): integer
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `guid` (bytes[16]): Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.
- `reasonHash` (Hash): Reason recorded for the inventory removal. 0xE4DF46D5 is an observed removal reason.

## Returns

Inventory transaction result. Its numeric codes are unconfirmed.

## Notes

Client only. Seen in game on 20/12/2026.

## Example

```lua
local found, guid = GetPedWeaponGuidAtAttachPoint(PlayerPedId(), 0, false)
if found then RemoveWeaponFromPedByGuid(PlayerPedId(), guid) end
```

See also: GetPedWeaponGuidAtAttachPoint, SetCurrentPedWeaponByGuid, GetAmmoInPedWeaponFromGuid
