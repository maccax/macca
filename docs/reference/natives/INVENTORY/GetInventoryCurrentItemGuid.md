---
name: GetInventoryCurrentItemGuid
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetInventoryCurrentItemGuid

Returns the identifier of the current item of an inventory.

```lua
GetInventoryCurrentItemGuid(inventoryId: integer): bytes[16]
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory supplying the selected entry.

## Returns

- `guid` (bytes[16]): The identifier of the item.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local guid = GetInventoryCurrentItemGuid(0)
print(guid)
```
