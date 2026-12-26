---
name: ItemDatabaseFillOutAcquireCosts
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# ItemDatabaseFillOutAcquireCosts

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Fills a list with the item's acquisition costs. An unsuccessful lookup resizes the list to zero.

```lua
ItemDatabaseFillOutAcquireCosts(itemHash: Hash, costs: bytes[8], reserved: integer = 0): (boolean, bytes[8])
```

## Parameters

- `itemHash` (Hash): Catalog item hash.
- `costs` (bytes[8]): Address of a managed cost list reference. A null reference requests a new list.
- `reserved` (integer): Reserved slot, leave at zero.

## Returns

- `result` (boolean): Fills a list with the item's acquisition costs. An unsuccessful lookup resizes the list to zero.
- `costs` (bytes[8]): Address of a managed cost list reference. A null reference requests a new list.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ItemDatabaseFillOutAcquireCosts(itemHash, costs)
```
