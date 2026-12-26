---
name: ItemDatabaseGetAcquireCostWithQuantity
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# ItemDatabaseGetAcquireCostWithQuantity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads an acquisition cost by index and recalculates amounts for the supplied quantity. Zero requests base amounts.

```lua
ItemDatabaseGetAcquireCostWithQuantity(itemKey: Hash, costIndex: integer, costOption: integer, quantity: integer, costContext: integer): (boolean, bytes[32])
```

## Parameters

- `itemKey` (Hash): Item database key.
- `costIndex` (integer): Zero-based index among the item's acquisition costs.
- `costOption` (integer): Calculation option, zero observed.
- `quantity` (integer): Quantity for calculation, zero for a plain read and one for a single unit.
- `costContext` (integer): Context passed to cost calculation, zero observed.

## Returns

- `result` (boolean): Reads an acquisition cost by index and recalculates amounts for the supplied quantity. Zero requests base amounts.
- `costOut` (bytes[32]): Receives the record and managed references to amount and key lists.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- itemKey: item database key
-- costIndex: zero-based index among the item's acquisition costs
-- costOption: calculation option, zero observed
-- quantity: quantity for calculation, zero for a plain read and one for a single unit
-- costContext: context passed to cost calculation, zero observed
print(ItemDatabaseGetAcquireCostWithQuantity(itemKey, costIndex, costOption, quantity, costContext))
```
