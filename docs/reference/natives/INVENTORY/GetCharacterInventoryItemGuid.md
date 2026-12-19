---
name: GetCharacterInventoryItemGuid
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetCharacterInventoryItemGuid

Gets the inventory item ID associated with the character.

```lua
GetCharacterInventoryItemGuid(inventoryId: integer): bytes[16]
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.

## Returns

- `guidOut` (bytes[16]): Instance ID as four 32-bit words.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local guidOut = GetCharacterInventoryItemGuid(0)
print(guidOut)
```

See also: InventoryGetInventoryItem, InventoryGetChildrenInSlotCount
