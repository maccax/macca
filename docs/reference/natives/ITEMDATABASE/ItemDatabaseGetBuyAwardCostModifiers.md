---
name: ItemDatabaseGetBuyAwardCostModifiers
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# ItemDatabaseGetBuyAwardCostModifiers

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
ItemDatabaseGetBuyAwardCostModifiers(buyAwardHash)
```
