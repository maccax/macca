---
name: SetEntityInventoryItemGuid
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# SetEntityInventoryItemGuid

Links the entity to a verified inventory item. An empty input can reset the current link.

```lua
SetEntityInventoryItemGuid(inventoryId: integer, entity: Entity, itemGuid: bytes[16]): void
```

## Parameters

- `inventoryId` (integer): Owning inventory ID. Zero can clear an existing link.
- `entity` (Entity): Handle of the target entity.
- `itemGuid` (bytes[16]): Item instance GUID in four 32-bit words. An absent GUID can clear the current link.

## Returns

No return value.

## Notes

Experimental client call.
