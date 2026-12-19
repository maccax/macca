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
GetInventoryItemPathData(inventoryId: integer, arg2: integer, itemKey: integer, arg4: integer, result: int64): (boolean, int64)
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory to search.
- `arg2` (integer): 32-bit integer. Its domain is unconfirmed.
- `itemKey` (integer): Item definition key.
- `arg4` (integer): 32-bit integer. Its domain is unconfirmed.
- `result` (int64): Managed record reference reused or replaced.

## Returns

- `result` (boolean): result
- `result` (int64): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetInventoryItemPathData(0, 0, 0, 0, 0)
print(result, result)
```
