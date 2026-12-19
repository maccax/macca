---
name: GetInventoryCategoryItemGuid
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# GetInventoryCategoryItemGuid

Copies the inventory item GUID for a category numbered 0 through 12. Supply storage for four 32-bit words.

```lua
GetInventoryCategoryItemGuid(inventoryId: uint32, categoryIndex: integer): (boolean, bytes[16])
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to use.
- `categoryIndex` (integer): Category index from 0 through 12.

## Returns

- `found` (boolean): True if an instance was found for this category.
- `guidOut` (bytes[16]): Instance ID as four 32-bit words.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, guidOut = GetInventoryCategoryItemGuid(0, 0)
print(found, guidOut)
```
