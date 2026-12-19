---
name: GetInventoryItemGuidsByItemKey
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetInventoryItemGuidsByItemKey

Looks up items directly by definition and writes the list of instance identifiers.

```lua
GetInventoryItemGuidsByItemKey(inventoryId: integer, itemKey: integer, selector: integer): (boolean, int64)
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory to search.
- `itemKey` (integer): Definition key for the requested item.
- `selector` (integer): 32-bit integer. Its domain is unconfirmed.

## Returns

- `result` (boolean): result
- `result` (int64): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetInventoryItemGuidsByItemKey(0, 0, 0)
print(result, result)
```
