---
name: GetCurrentAmmoTypeFromGuid
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetCurrentAmmoTypeFromGuid

Reads the ammunition type selected for one inventory weapon instance.

```lua
GetCurrentAmmoTypeFromGuid(ped: Ped, guid: bytes[16]): Hash
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `guid` (bytes[16]): Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.

## Returns

Selected ammunition type hash, or 0 if the lookup fails.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCurrentAmmoTypeFromGuid(PlayerPedId(), guid))
```

See also: GetAmmoRecommendedTypeForWeapon, GetPedAmmoTypeFromWeapon, SetAmmoTypeForPedWeapon
