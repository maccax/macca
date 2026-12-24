---
name: GetAmmoInPedWeaponFromGuid
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetAmmoInPedWeaponFromGuid

Reads the ammunition count associated with a weapon instance.

```lua
GetAmmoInPedWeaponFromGuid(ped: Ped, guid: bytes[16]): integer
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `guid` (bytes[16]): Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.

## Returns

Round count. Equipped and stowed instances can use different counters, including the reserve for a stowed weapon.

## Notes

Client only. Checked in game on 19/12/2026: 120 rounds for the weapon asked.

## Example

```lua
-- the rounds left for the weapon in hand
local found, guid = GetPedWeaponGuidAtAttachPoint(PlayerPedId(), 0, true)
if found then print(GetAmmoInPedWeaponFromGuid(PlayerPedId(), guid)) end
```

See also: GetPedWeaponGuidAtAttachPoint, RemoveWeaponFromPedByGuid, SetCurrentPedWeaponByGuid
