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

The number of the transaction, for GetInventoryTransactionState on the next frames.

## Notes

Client only. Seen in game on 23/12/2026. It takes a weapon a script gave. The game refuses it (state 6) for a weapon that belongs to the ped, such as the pistol of the start or the gun of a guard: RemoveWeaponFromPed does both.

## Example

```lua
local found, guid = GetPedWeaponGuidAtAttachPoint(PlayerPedId(), 0, false)
if found then RemoveWeaponFromPedByGuid(PlayerPedId(), guid) end
```

See also: RemoveWeaponFromPed, GetPedWeaponGuidAtAttachPoint, GetInventoryTransactionState
