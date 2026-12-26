---
name: GetInventoryItemGuidsByItemKey
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetInventoryItemGuidsByItemKey

Looks up the instances of an item by its definition.

```lua
GetInventoryItemGuidsByItemKey(inventoryId: integer, itemKey: integer, selector: integer): (boolean, int64)
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory to search.
- `itemKey` (integer): Definition key for the requested item.
- `selector` (integer): 32-bit integer. Its domain is not confirmed yet.

## Returns

- `found` (boolean): True when the game found it.
- `guids` (int64): The list of identifiers, as the game keeps it.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, guids = GetInventoryItemGuidsByItemKey(0, 0, 0)
print(found, guids)
```
