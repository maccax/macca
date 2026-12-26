---
name: Unnamed_14453
kind: native
category: INVENTORY
status: experimental
confidence: guess
---

# Unnamed_14453

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Builds a request from an identifier and three counted arrays. It skips related identifiers equal to the primary identifier or with a low halfword of 65535. Each of the last two arrays has 12-byte elements.

```lua
Unnamed_14453(inventoryId: integer, relatedIds: input pointer, firstEntries: input pointer, secondEntries: input pointer, option: boolean, context: int64, selector: integer): int64
```

## Parameters

- `inventoryId` (integer): Identifies the inventory or entry to resolve.
- `relatedIds` (input pointer): Counted array of identifiers. The table provides the element stride. The observed memory access extends at least 20 bytes from the base.
- `firstEntries` (input pointer): First counted array of 12-byte elements. The observed memory access extends at least 12 bytes from the base. Seen in the game: 0.
- `secondEntries` (input pointer): Second counted array of 12-byte elements. The observed memory access extends at least 12 bytes from the base. Seen in the game: 0.
- `option` (boolean): Boolean in position 5. What exactly it is for is not known yet. Seen in the game: 1.
- `context` (int64): 64-bit value in position 6. What exactly it is for is not known yet.
- `selector` (integer): Selects the record to inspect. Seen in the game: 38325, 32091.

## Returns

64-bit value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14453` is a placeholder. An idea? Open an issue.
