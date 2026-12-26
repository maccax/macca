---
name: GetMaxAmmoInClipByInventoryUid
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# GetMaxAmmoInClipByInventoryUid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Computes the magazine capacity for a weapon instance in the inventory.

```lua
GetMaxAmmoInClipByInventoryUid(inventoryId: integer, itemUid: bytes[16]): integer
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory to search.
- `itemUid` (bytes[16]): Weapon instance identifier in four words.

## Returns

Signed 32-bit result.

## Notes

Client only.
