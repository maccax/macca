---
name: GetInventoryItemPathData
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# GetInventoryItemPathData

Builds a structured managed output from four selectors. Item path lookups occur alongside this operation.

```lua
GetInventoryItemPathData(inventoryId: integer, arg2: integer, itemKey: integer, arg4: integer): (boolean, table)
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory to search.
- `arg2` (integer): 32-bit integer. Its domain is not confirmed yet.
- `itemKey` (integer): Item definition key.
- `arg4` (integer): 32-bit integer. Its domain is not confirmed yet.

## Returns

- `any` (boolean): True when the list is not empty.
- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local any, entries = GetInventoryItemPathData(inventoryId, 0, itemKey, 0)
print(any, #entries)
```
