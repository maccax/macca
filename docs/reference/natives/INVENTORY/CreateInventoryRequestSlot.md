---
name: CreateInventoryRequestSlot
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# CreateInventoryRequestSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Prepares a request using six references. Returns a slot from 0 to 19 or -1 on failure.

```lua
CreateInventoryRequestSlot(inventoryId: integer, requestPartA: int64, requestPartB: int64, requestPartC: int64, requestPartD: int64, requestPartE: int64, requestPartF: int64): integer
```

## Parameters

- `inventoryId` (integer): Existing inventory ID.
- `requestPartA` (int64): Non-null managed reference to request part A. Contents unknown.
- `requestPartB` (int64): Non-null managed reference to request part B. Contents unknown.
- `requestPartC` (int64): Non-null managed reference to request part C. Contents unknown.
- `requestPartD` (int64): Non-null managed reference to request part D. Contents unknown.
- `requestPartE` (int64): Non-null managed reference to request part E. Contents unknown.
- `requestPartF` (int64): Non-null managed reference to request part F. Contents unknown.

## Returns

Prepares a request using six references. Returns a slot from 0 to 19 or -1 on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CreateInventoryRequestSlot(inventoryId, requestPartA, requestPartB, requestPartC, requestPartD, requestPartE, requestPartF)
```
