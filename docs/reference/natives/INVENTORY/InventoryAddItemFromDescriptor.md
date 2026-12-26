---
name: InventoryAddItemFromDescriptor
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# InventoryAddItemFromDescriptor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits an inventory addition request with a destination reference. Returns a transaction ID or the failure value.

```lua
InventoryAddItemFromDescriptor(inventoryId: integer, inventoryRequest: int64): integer
```

## Parameters

- `inventoryId` (integer): Existing inventory ID.
- `inventoryRequest` (int64): Managed reference of the expected request type. Request layouts are not interchangeable.

## Returns

Submits an inventory addition request with a destination reference. Returns a transaction ID or the failure value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
InventoryAddItemFromDescriptor(inventoryId, inventoryRequest)
```
