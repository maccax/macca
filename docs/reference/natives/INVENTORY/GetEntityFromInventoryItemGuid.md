---
name: GetEntityFromInventoryItemGuid
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# GetEntityFromInventoryItemGuid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Obtains the world entity corresponding to a validated inventory entry.

```lua
GetEntityFromInventoryItemGuid(inventoryId: integer, itemGuid: bytes[16]): Entity
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory to search.
- `itemGuid` (bytes[16]): Sixteen-byte item instance identifier.

## Returns

An entity reference, or zero for a null reference.

## Notes

Client only.
