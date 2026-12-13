---
name: GetCharacterInventoryItemGuid
kind: native
category: INVENTORY
status: experimental
confidence: guess
---

# GetCharacterInventoryItemGuid

Writes the active inventory record's two-word identifier into the caller's buffer.

```lua
GetCharacterInventoryItemGuid(inventoryId: integer, output: script reference): void
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory supplying the selected entry.
- `output` (script reference): Caller-owned writable output. Its complete layout is unresolved.

## Returns

No return value.

## Notes

A complete Lua binding is unavailable.

See also: InventoryGetInventoryItem, InventoryGetChildrenInSlotCount
