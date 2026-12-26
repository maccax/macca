---
name: CanUseAmmoTypeForInventoryItem
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# CanUseAmmoTypeForInventoryItem

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether this inventory item can use an ammo type.

```lua
CanUseAmmoTypeForInventoryItem(inventoryId: integer, itemGuid: bytes[16], ammoType: Hash): boolean
```

## Parameters

- `inventoryId` (integer): Loaded inventory ID.
- `itemGuid` (bytes[16]): 16-byte item identifier.
- `ammoType` (Hash): Ammo type hash.

## Returns

Checks whether this inventory item can use an ammo type.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CanUseAmmoTypeForInventoryItem(inventoryId, itemGuid, ammoType)
```
