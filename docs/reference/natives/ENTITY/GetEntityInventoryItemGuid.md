---
name: GetEntityInventoryItemGuid
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# GetEntityInventoryItemGuid

Reads the inventory and item identifier associated with the entity. Initializes the outputs if the lookup fails.

```lua
GetEntityInventoryItemGuid(entity: Entity): (integer, bytes[16])
```

## Parameters

- `entity` (Entity): Existing world entity.

## Returns

- `inventoryId` (integer): Receives the inventory identifier, initially zero.
- `itemGuid` (bytes[16]): Receives the full sixteen-byte item identifier.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetEntityInventoryItemGuid(PlayerPedId()))
```
