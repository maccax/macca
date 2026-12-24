---
name: CreateInventoryCollectionInSlot
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# CreateInventoryCollectionInSlot

Creates an inventory collection and returns its reserved slot. Returns minus one on failure. Release the slot when done.

```lua
CreateInventoryCollectionInSlot(inventoryId: integer, filter: integer, index: integer): integer
```

## Parameters

- `inventoryId` (integer): Inventory in which to create the collection.
- `filter` (integer): Filter passed to collection creation.
- `index` (integer): Minus one omits the mask, otherwise the low three bits select one bit.

## Returns

Signed 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local inventory = InventoryGetInventoryIdFromPed(PlayerPedId())
print(CreateInventoryCollectionInSlot(inventory, 0, 0))
```
