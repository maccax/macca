---
name: InventoryRemoveItemFromDescriptor
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# InventoryRemoveItemFromDescriptor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a removal request by item reference. An existing record can supply the key. Returns a transaction ID or the failure value.

```lua
InventoryRemoveItemFromDescriptor(inventoryId: integer, inventoryRequest: int64): integer
```

## Parameters

- `inventoryId` (integer): Existing inventory ID.
- `inventoryRequest` (int64): Managed reference of the expected request type. Request layouts are not interchangeable.

## Returns

Submits a removal request by item reference. An existing record can supply the key. Returns a transaction ID or the failure value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
InventoryRemoveItemFromDescriptor(inventoryId, inventoryRequest)
```
