---
name: InventoryRemoveItemFromDescriptor
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# InventoryRemoveItemFromDescriptor

Submits a removal request by item reference. An existing record can supply the key. Returns a transaction ID or the failure value.

```lua
InventoryRemoveItemFromDescriptor(inventoryId: integer, inventoryRequest: int64): integer
```

## Parameters

- `inventoryId` (integer): Existing inventory ID.
- `inventoryRequest` (int64): Managed reference of the expected request type. Request layouts are not interchangeable.

## Returns

The inventory removal transaction ID, or the failure value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(InventoryRemoveItemFromDescriptor(0, 0))
```
