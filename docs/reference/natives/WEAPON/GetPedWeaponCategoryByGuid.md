---
name: GetPedWeaponCategoryByGuid
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# GetPedWeaponCategoryByGuid

Reads a weapon classification key for the ped's item instance. Returns zero on lookup failure.

```lua
GetPedWeaponCategoryByGuid(ped: Ped, itemGuid: bytes[16]): Hash
```

## Parameters

- `ped` (Ped): Ped in the world.
- `itemGuid` (bytes[16]): Full 16-byte item instance ID.

## Returns

Reads a weapon classification key for the ped's item instance. Returns zero on lookup failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- itemGuid: full 16-byte item instance ID
print(GetPedWeaponCategoryByGuid(PlayerPedId(), itemGuid))
```
