---
name: GetInventoryEntity
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetInventoryEntity

Returns the entity associated with an inventory, or a null reference when no entity is available.

```lua
GetInventoryEntity(inventoryId: uint32): Entity
```

## Parameters

- `inventoryId` (uint32): Identifies the inventory or entry to resolve.

## Returns

Entity reference. Returns the entity associated with an inventory, or a null reference when no entity is available.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetInventoryEntity(0))
```
