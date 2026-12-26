---
name: ItemDatabaseGetBuyAwardCostModifiers
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# ItemDatabaseGetBuyAwardCostModifiers

Gets a list of modifiers for a purchasable award. Returns false if its record cannot be found.

```lua
ItemDatabaseGetBuyAwardCostModifiers(buyAwardHash: Hash, reserved: integer = 0): (boolean, bytes[8])
```

## Parameters

- `buyAwardHash` (Hash): Hash of a purchasable award.
- `reserved` (integer): Reserved slot, leave at zero.

## Returns

- `result` (boolean): Gets a list of modifiers for a purchasable award. Returns false if its record cannot be found.
- `modifiersOut` (bytes[8]): Receives a managed reference to the list of modifiers.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, modifiersOut = ItemDatabaseGetBuyAwardCostModifiers(buyAwardHash)
print(result, modifiersOut)
```
