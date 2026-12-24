---
name: UpdateInventoryEntryFromDescriptor
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# UpdateInventoryEntryFromDescriptor

Copies fields from a managed object of the expected type to an inventory record. A missing record or incompatible type gives false.

```lua
UpdateInventoryEntryFromDescriptor(inventoryId: integer, entryId: integer, descriptor: int64): boolean
```

## Parameters

- `inventoryId` (integer): Identifies the inventory or entry to resolve.
- `entryId` (integer): Identifier of the registry entry.
- `descriptor` (int64): A valid managed object of the expected class. A raw number or byte buffer cannot supply this object.

## Returns

Boolean. A missing record or incompatible type gives false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local inventory = InventoryGetInventoryIdFromPed(PlayerPedId())
print(UpdateInventoryEntryFromDescriptor(inventory, 0, 0))
```
