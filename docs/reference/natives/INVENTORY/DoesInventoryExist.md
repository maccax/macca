---
name: DoesInventoryExist
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# DoesInventoryExist

Checks whether the inventory identifier resolves to an inventory.

```lua
DoesInventoryExist(inventoryId: integer): boolean
```

## Parameters

- `inventoryId` (integer): Inventory ID from InventoryGetInventoryIdFromPed. -1 denotes an unavailable inventory.

## Returns

true if the inventory identifier resolves to an inventory, otherwise false.

## Notes

Client only.

## Example

```lua
local id = InventoryGetInventoryIdFromPed(PlayerPedId())
print(DoesInventoryExist(id))
```

See also: InventoryGetInventoryItemCountWithItemId, InventoryGetInventoryIdFromPed
