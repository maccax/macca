---
name: GetPedWeaponCategoryByGuid
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# GetPedWeaponCategoryByGuid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
